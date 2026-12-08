// Kill-test harness for Jolt Physics (docs/ROADMAP.md G2.7, docs/spec/ACCEPTANCE.md KT-2 and KT-3).
//
// NOT engine code. A thin shell around Jolt's public API: it builds what the driver
// (tools/comparison/kt/driver.py) asks for, steps, and prints body states as raw float bit
// patterns. The scenes, the rounding, the host loops and every pass rule live in the Python
// driver and judge, once, for all engines. Nothing here applies a force or an impulse: a grabber
// is one of Jolt's own constraints (KT-3, "What counts as a grabber on an outside engine").
//
// The set-up code (layers, filters, allocator, job system) follows Jolt's own
// HelloWorld/HelloWorld.cpp (MIT licence, Jorrit Rouwe), release v5.7.0.
//
// Protocol: one command per line on stdin (see tools/comparison/README.md). Only `info`, `world`,
// `get` and `force` answer with one line on stdout.

#include <Jolt/Jolt.h>

#include <Jolt/Core/Factory.h>
#include <Jolt/Core/JobSystemThreadPool.h>
#include <Jolt/Core/TempAllocator.h>
#include <Jolt/Physics/Body/BodyCreationSettings.h>
#include <Jolt/Physics/Body/BodyLockMulti.h>
#include <Jolt/Physics/Collision/Shape/BoxShape.h>
#include <Jolt/Physics/Collision/Shape/SphereShape.h>
#include <Jolt/Physics/Constraints/SixDOFConstraint.h>
#include <Jolt/Physics/PhysicsSettings.h>
#include <Jolt/Physics/PhysicsSystem.h>
#include <Jolt/RegisterTypes.h>

#include <cstdarg>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <iostream>
#include <map>
#include <memory>
#include <sstream>
#include <string>
#include <thread>
#include <vector>

JPH_SUPPRESS_WARNINGS

using namespace JPH;

// The tick of every kill test: 60 Hz.
static const float cTick = 1.0f / 60.0f;
// KT-3: "its force limited to 400 N"; "Where the engine's constraint takes spring settings, they
// are 5 Hz and damping ratio 1." Jolt's motor takes a frequency and a damping ratio.
static const float cGrabMaxForce = 400.0f;
static const float cGrabHertz = 5.0f;
static const float cGrabRatio = 1.0f;

[[noreturn]] static void Fail(const std::string &inMessage)
{
	std::fprintf(stderr, "kt_jolt: %s\n", inMessage.c_str());
	std::exit(2);
}

static void TraceImpl(const char *inFMT, ...)
{
	va_list list;
	va_start(list, inFMT);
	char buffer[1024];
	vsnprintf(buffer, sizeof(buffer), inFMT, list);
	va_end(list);
	std::fprintf(stderr, "kt_jolt trace: %s\n", buffer);
}

#ifdef JPH_ENABLE_ASSERTS
static bool AssertFailedImpl(const char *inExpression, const char *inMessage, const char *inFile, uint inLine)
{
	std::fprintf(stderr, "kt_jolt assert: %s:%u: (%s) %s\n", inFile, inLine, inExpression, inMessage != nullptr ? inMessage : "");
	return true;
}
#endif

namespace Layers
{
	static constexpr ObjectLayer NON_MOVING = 0;
	static constexpr ObjectLayer MOVING = 1;
	// The kinematic bodies that carry a grabber's world end. They touch nothing.
	static constexpr ObjectLayer NO_COLLIDE = 2;
	static constexpr ObjectLayer NUM_LAYERS = 3;
}

class ObjectLayerPairFilterImpl : public ObjectLayerPairFilter
{
public:
	virtual bool ShouldCollide(ObjectLayer inObject1, ObjectLayer inObject2) const override
	{
		switch (inObject1)
		{
		case Layers::NON_MOVING:
			return inObject2 == Layers::MOVING;
		case Layers::MOVING:
			return inObject2 != Layers::NO_COLLIDE;
		default:
			return false;
		}
	}
};

namespace BroadPhaseLayers
{
	static constexpr BroadPhaseLayer NON_MOVING(0);
	static constexpr BroadPhaseLayer MOVING(1);
	static constexpr uint NUM_LAYERS(2);
}

class BPLayerInterfaceImpl final : public BroadPhaseLayerInterface
{
public:
	virtual uint GetNumBroadPhaseLayers() const override { return BroadPhaseLayers::NUM_LAYERS; }
	virtual BroadPhaseLayer GetBroadPhaseLayer(ObjectLayer inLayer) const override
	{
		return inLayer == Layers::NON_MOVING ? BroadPhaseLayers::NON_MOVING : BroadPhaseLayers::MOVING;
	}
#if defined(JPH_EXTERNAL_PROFILE) || defined(JPH_PROFILE_ENABLED)
	virtual const char *GetBroadPhaseLayerName(BroadPhaseLayer inLayer) const override
	{
		return inLayer == BroadPhaseLayers::NON_MOVING ? "NON_MOVING" : "MOVING";
	}
#endif
};

class ObjectVsBroadPhaseLayerFilterImpl : public ObjectVsBroadPhaseLayerFilter
{
public:
	virtual bool ShouldCollide(ObjectLayer inLayer1, BroadPhaseLayer inLayer2) const override
	{
		switch (inLayer1)
		{
		case Layers::NON_MOVING:
			return inLayer2 == BroadPhaseLayers::MOVING;
		case Layers::MOVING:
			return true;
		default:
			return false;
		}
	}
};

enum class ETargetMode
{
	// The world end is Body::sFixedToWorld; the driver moves the motor's target position.
	Anchor,
	// The world end is a kinematic body; the driver moves it with BodyInterface::MoveKinematic.
	Kinematic,
};

struct Grab
{
	Ref<SixDOFConstraint> mConstraint;
	BodyID mMover;	   // invalid in anchor mode
	Vec3 mFirstTarget; // anchor mode: the target the constraint was created with
};

struct Sim
{
	BPLayerInterfaceImpl mBroadPhaseLayers;
	ObjectVsBroadPhaseLayerFilterImpl mObjectVsBroadPhase;
	ObjectLayerPairFilterImpl mObjectVsObject;
	PhysicsSystem mSystem;
	std::map<unsigned, BodyID> mCubes;
	std::map<unsigned, Grab> mGrabs;
	int mCollisionSteps = 1;
	bool mHasCandidate = false;
	ETargetMode mMode = ETargetMode::Anchor;
	EMotionQuality mCubeQuality = EMotionQuality::Discrete;
};

static double Num(const std::vector<std::string> &inWords, size_t inIndex)
{
	if (inIndex >= inWords.size())
		Fail("missing number in: " + inWords[0]);
	char *end = nullptr;
	double v = std::strtod(inWords[inIndex].c_str(), &end);
	if (end == inWords[inIndex].c_str() || *end != 0)
		Fail("bad number '" + inWords[inIndex] + "' in: " + inWords[0]);
	return v;
}

static Vec3 V3(const std::vector<std::string> &inWords, size_t inIndex)
{
	return Vec3(float(Num(inWords, inIndex)), float(Num(inWords, inIndex + 1)), float(Num(inWords, inIndex + 2)));
}

static void Hex(std::string &ioOut, float inValue)
{
	uint32 bits;
	std::memcpy(&bits, &inValue, sizeof(bits));
	char buffer[16];
	std::snprintf(buffer, sizeof(buffer), " %08x", bits);
	ioOut += buffer;
}

static void Hex3(std::string &ioOut, Vec3Arg inValue)
{
	Hex(ioOut, inValue.GetX());
	Hex(ioOut, inValue.GetY());
	Hex(ioOut, inValue.GetZ());
}

static std::unique_ptr<Sim> NewWorld(const std::vector<std::string> &inWords, std::string &outReply)
{
	// world gx gy gz mult slop ccd candidate mode
	std::unique_ptr<Sim> sim(new Sim);
	// Capacities as in HelloWorld; the kill tests use at most 21 bodies.
	sim->mSystem.Init(1024, 0, 1024, 1024, sim->mBroadPhaseLayers, sim->mObjectVsBroadPhase, sim->mObjectVsObject);
	sim->mSystem.SetGravity(V3(inWords, 1));

	int mult = int(Num(inWords, 4));
	PhysicsSettings defaults;
	PhysicsSettings settings;
	// "Every solver count the engine has ... at twice its default; at four times."
	settings.mNumVelocitySteps = defaults.mNumVelocitySteps * uint(mult);
	settings.mNumPositionSteps = defaults.mNumPositionSteps * uint(mult);
	sim->mCollisionSteps = 1 * mult; // HelloWorld's cCollisionSteps = 1 is Jolt's documented default
	if (inWords[5] != "default")
		settings.mPenetrationSlop = float(Num(inWords, 5));
	sim->mSystem.SetPhysicsSettings(settings);

	const char *quality = "default(Discrete)";
	if (inWords[6] == "off")
	{
		sim->mCubeQuality = EMotionQuality::Discrete;
		quality = "Discrete";
	}
	else if (inWords[6] == "on")
	{
		sim->mCubeQuality = EMotionQuality::LinearCast;
		quality = "LinearCast";
	}
	else if (inWords[6] != "default")
		Fail("unknown ccd setting " + inWords[6]);

	if (inWords[7] == "sixdof")
		sim->mHasCandidate = true;
	else if (inWords[7] != "none")
		Fail("unknown candidate " + inWords[7]);

	if (inWords[8] == "anchor")
		sim->mMode = ETargetMode::Anchor;
	else if (inWords[8] == "kinematic")
		sim->mMode = ETargetMode::Kinematic;
	else
		Fail("unknown target mode " + inWords[8]);

	char buffer[1024];
	std::snprintf(buffer, sizeof(buffer),
		"ok dt=%.9g collision_steps=%d mNumVelocitySteps=%u mNumPositionSteps=%u mPenetrationSlop=%.9g "
		"mBaumgarte=%.9g mSpeculativeContactDistance=%.9g mLinearCastThreshold=%.9g mLinearCastMaxPenetration=%.9g "
		"mMinVelocityForRestitution=%.9g mConstraintWarmStart=%d mUseBodyPairContactCache=%d mUseManifoldReduction=%d "
		"mUseLargeIslandSplitter=%d cube_motion_quality=%s",
		double(cTick), sim->mCollisionSteps, settings.mNumVelocitySteps, settings.mNumPositionSteps, double(settings.mPenetrationSlop),
		double(settings.mBaumgarte), double(settings.mSpeculativeContactDistance), double(settings.mLinearCastThreshold),
		double(settings.mLinearCastMaxPenetration), double(settings.mMinVelocityForRestitution), int(settings.mConstraintWarmStart),
		int(settings.mUseBodyPairContactCache), int(settings.mUseManifoldReduction), int(settings.mUseLargeIslandSplitter), quality);
	outReply = buffer;
	return sim;
}

static ShapeRefC MakeBox(Vec3Arg inHalfExtent)
{
	// Default convex radius (cDefaultConvexRadius = 0.05 m): Jolt rounds the box's edges inside
	// the given half extent, the outer size is unchanged.
	BoxShapeSettings settings(inHalfExtent);
	ShapeSettings::ShapeResult result = settings.Create();
	if (result.HasError())
		Fail(std::string("box shape: ") + result.GetError().c_str());
	return result.Get();
}

static void AddStatic(Sim &ioSim, const std::vector<std::string> &inWords)
{
	// static hx hy hz px py pz friction restitution
	BodyCreationSettings settings(MakeBox(V3(inWords, 1)), RVec3(V3(inWords, 4)), Quat::sIdentity(), EMotionType::Static, Layers::NON_MOVING);
	settings.mFriction = float(Num(inWords, 7));
	settings.mRestitution = float(Num(inWords, 8));
	BodyID id = ioSim.mSystem.GetBodyInterface().CreateAndAddBody(settings, EActivation::DontActivate);
	if (id.IsInvalid())
		Fail("could not create a static body");
}

static void AddCube(Sim &ioSim, const std::vector<std::string> &inWords)
{
	// cube id side mass px py pz friction restitution
	unsigned id = unsigned(Num(inWords, 1));
	float half = float(Num(inWords, 2) / 2.0);
	BodyCreationSettings settings(MakeBox(Vec3::sReplicate(half)), RVec3(V3(inWords, 4)), Quat::sIdentity(), EMotionType::Dynamic, Layers::MOVING);
	// Mass as given; Jolt scales the box's own inertia to it: m s^2 / 6 for a cube.
	settings.mOverrideMassProperties = EOverrideMassProperties::CalculateInertia;
	settings.mMassPropertiesOverride.mMass = float(Num(inWords, 3));
	settings.mFriction = float(Num(inWords, 7));
	settings.mRestitution = float(Num(inWords, 8));
	settings.mAllowSleeping = false; // "sleeping disabled" (KT-2)
	settings.mMotionQuality = ioSim.mCubeQuality;
	BodyID body = ioSim.mSystem.GetBodyInterface().CreateAndAddBody(settings, EActivation::Activate);
	if (body.IsInvalid())
		Fail("could not create a cube");
	ioSim.mCubes[id] = body;
}

static std::string Get(Sim &ioSim)
{
	std::string out = "s";
	BodyInterface &bi = ioSim.mSystem.GetBodyInterface();
	for (const auto &entry : ioSim.mCubes)
	{
		RVec3 position;
		Quat rotation;
		Vec3 linear, angular;
		bi.GetPositionAndRotation(entry.second, position, rotation);
		bi.GetLinearAndAngularVelocity(entry.second, linear, angular);
		Hex3(out, Vec3(position));
		Hex(out, rotation.GetX());
		Hex(out, rotation.GetY());
		Hex(out, rotation.GetZ());
		Hex(out, rotation.GetW());
		Hex3(out, linear);
		Hex3(out, angular);
	}
	return out;
}

static void Set(Sim &ioSim, const std::vector<std::string> &inWords)
{
	// set id px py pz qx qy qz qw vx vy vz wx wy wz
	auto found = ioSim.mCubes.find(unsigned(Num(inWords, 1)));
	if (found == ioSim.mCubes.end())
		Fail("set: unknown cube");
	BodyInterface &bi = ioSim.mSystem.GetBodyInterface();
	Quat rotation(float(Num(inWords, 5)), float(Num(inWords, 6)), float(Num(inWords, 7)), float(Num(inWords, 8)));
	// Position and rotation have Jolt's "do not wake" option. The velocity setter has none.
	bi.SetPositionAndRotation(found->second, RVec3(V3(inWords, 2)), rotation, EActivation::DontActivate);
	bi.SetLinearAndAngularVelocity(found->second, V3(inWords, 9), V3(inWords, 12));
}

static void AddGrab(Sim &ioSim, const std::vector<std::string> &inWords)
{
	// grab gid cube ax ay az tx ty tz
	if (!ioSim.mHasCandidate)
		Fail("grab: this world has no grabber candidate");
	unsigned gid = unsigned(Num(inWords, 1));
	auto cube = ioSim.mCubes.find(unsigned(Num(inWords, 2)));
	if (cube == ioSim.mCubes.end())
		Fail("grab: unknown cube");
	Vec3 anchor = V3(inWords, 3);
	Vec3 target = V3(inWords, 6);
	BodyInterface &bi = ioSim.mSystem.GetBodyInterface();

	Grab grab;
	grab.mFirstTarget = target;
	SixDOFConstraintSettings settings;
	// Every axis is free by default; nothing is locked or limited. The three translation axes
	// get a position motor each. No rotation motor: the grabber has no angular part.
	settings.mSpace = EConstraintSpace::LocalToBodyCOM;
	settings.mPosition2 = RVec3(anchor);
	for (int axis = SixDOFConstraintSettings::TranslationX; axis <= SixDOFConstraintSettings::TranslationZ; ++axis)
	{
		settings.mMotorSettings[axis] = MotorSettings(cGrabHertz, cGrabRatio);
		settings.mMotorSettings[axis].SetForceLimit(cGrabMaxForce);
	}

	const BodyLockInterface &locks = ioSim.mSystem.GetBodyLockInterface();
	if (ioSim.mMode == ETargetMode::Anchor)
	{
		// Body::sFixedToWorld sits at the origin, so its local frame is the world frame.
		settings.mPosition1 = RVec3(target);
		BodyLockWrite lock(locks, cube->second);
		if (!lock.Succeeded())
			Fail("grab: could not lock the cube");
		grab.mConstraint = static_cast<SixDOFConstraint *>(settings.Create(Body::sFixedToWorld, lock.GetBody()));
	}
	else
	{
		BodyCreationSettings mover(new SphereShape(0.01f), RVec3(target), Quat::sIdentity(), EMotionType::Kinematic, Layers::NO_COLLIDE);
		mover.mAllowSleeping = false;
		grab.mMover = bi.CreateAndAddBody(mover, EActivation::Activate);
		if (grab.mMover.IsInvalid())
			Fail("grab: could not create the kinematic body");
		settings.mPosition1 = RVec3::sZero();
		BodyID ids[2] = { grab.mMover, cube->second };
		BodyLockMultiWrite lock(locks, ids, 2);
		Body *mover_body = lock.GetBody(0);
		Body *cube_body = lock.GetBody(1);
		if (mover_body == nullptr || cube_body == nullptr)
			Fail("grab: could not lock the bodies");
		grab.mConstraint = static_cast<SixDOFConstraint *>(settings.Create(*mover_body, *cube_body));
	}
	for (int axis = SixDOFConstraintSettings::TranslationX; axis <= SixDOFConstraintSettings::TranslationZ; ++axis)
		grab.mConstraint->SetMotorState(SixDOFConstraintSettings::EAxis(axis), EMotorState::Position);
	grab.mConstraint->SetTargetPositionCS(Vec3::sZero());
	ioSim.mSystem.AddConstraint(grab.mConstraint);
	ioSim.mGrabs[gid] = grab;
}

static void SetTarget(Sim &ioSim, const std::vector<std::string> &inWords)
{
	// target gid tx ty tz
	auto found = ioSim.mGrabs.find(unsigned(Num(inWords, 1)));
	if (found == ioSim.mGrabs.end())
		Fail("target: unknown grabber");
	Vec3 target = V3(inWords, 2);
	if (ioSim.mMode == ETargetMode::Anchor)
		// The motor drives (anchor on the cube) - (anchor in the world) to this offset.
		found->second.mConstraint->SetTargetPositionCS(target - found->second.mFirstTarget);
	else
		ioSim.mSystem.GetBodyInterface().MoveKinematic(found->second.mMover, RVec3(target), Quat::sIdentity(), cTick);
}

static void Release(Sim &ioSim, const std::vector<std::string> &inWords)
{
	auto found = ioSim.mGrabs.find(unsigned(Num(inWords, 1)));
	if (found == ioSim.mGrabs.end())
		Fail("release: unknown grabber");
	ioSim.mSystem.RemoveConstraint(found->second.mConstraint);
	if (!found->second.mMover.IsInvalid())
	{
		BodyInterface &bi = ioSim.mSystem.GetBodyInterface();
		bi.RemoveBody(found->second.mMover);
		bi.DestroyBody(found->second.mMover);
	}
	ioSim.mGrabs.erase(found);
}

static std::string Force(Sim &ioSim, const std::vector<std::string> &inWords)
{
	// Jolt reports the motor's impulse of the last (sub)step; force = impulse / (sub)step length.
	auto found = ioSim.mGrabs.find(unsigned(Num(inWords, 1)));
	if (found == ioSim.mGrabs.end())
		Fail("force: unknown grabber");
	Vec3 lambda = found->second.mConstraint->GetTotalLambdaMotorTranslation();
	std::string out = "f";
	Hex3(out, lambda / (cTick / float(ioSim.mCollisionSteps)));
	return out;
}

static std::string Info(unsigned inThreads)
{
	PhysicsSettings settings;
	BodyCreationSettings body;
	char buffer[1536];
	std::snprintf(buffer, sizeof(buffer),
		"info engine=JoltPhysics version=%d.%d.%d real=%s default_collision_steps=1 default_mNumVelocitySteps=%u default_mNumPositionSteps=%u "
		"default_mPenetrationSlop=%.9g body_mLinearDamping=%.9g body_mAngularDamping=%.9g body_mMaxLinearVelocity=%.9g "
		"body_mMaxAngularVelocity=%.9g body_mApplyGyroscopicForce=%d body_mMotionQuality_default=Discrete "
		"box_convex_radius=%.9g friction_combine=sqrt(f1*f2) restitution_combine=max "
		"grab_spring_form=frequency_and_damping_ratio grab_hertz=%.9g grab_ratio=%.9g grab_max_force=%.9g "
		"joint_force_unit=N(motor_lambda/substep) threads=%u job_system=JobSystemThreadPool",
		JPH_VERSION_MAJOR, JPH_VERSION_MINOR, JPH_VERSION_PATCH,
#ifdef JPH_DOUBLE_PRECISION
		"f64_positions",
#else
		"f32",
#endif
		settings.mNumVelocitySteps, settings.mNumPositionSteps, double(settings.mPenetrationSlop), double(body.mLinearDamping),
		double(body.mAngularDamping), double(body.mMaxLinearVelocity), double(body.mMaxAngularVelocity), int(body.mApplyGyroscopicForce),
		double(cDefaultConvexRadius), double(cGrabHertz), double(cGrabRatio), double(cGrabMaxForce), inThreads);
	return buffer;
}

int main()
{
	RegisterDefaultAllocator();
	Trace = TraceImpl;
	JPH_IF_ENABLE_ASSERTS(AssertFailed = AssertFailedImpl;)
	Factory::sInstance = new Factory();
	RegisterTypes();

	// As HelloWorld: a 10 MB temp allocator and a thread pool with one thread less than the
	// machine has. Jolt documents its simulation as deterministic for any thread count.
	TempAllocatorImpl temp_allocator(10 * 1024 * 1024);
	unsigned threads = std::thread::hardware_concurrency() > 1 ? std::thread::hardware_concurrency() - 1 : 1;
	JobSystemThreadPool job_system(cMaxPhysicsJobs, cMaxPhysicsBarriers, int(threads));

	std::unique_ptr<Sim> sim;
	std::string line;
	while (std::getline(std::cin, line))
	{
		std::istringstream stream(line);
		std::vector<std::string> words;
		for (std::string word; stream >> word;)
			words.push_back(word);
		if (words.empty())
			continue;
		const std::string &cmd = words[0];
		std::string reply;
		if (cmd == "info")
			reply = Info(threads);
		else if (cmd == "world")
		{
			if (words.size() < 9)
				Fail("world: too few words");
			sim.reset();
			sim = NewWorld(words, reply);
		}
		else if (cmd == "quit")
			break;
		else
		{
			if (!sim)
				Fail("no world yet");
			if (cmd == "static")
				AddStatic(*sim, words);
			else if (cmd == "cube")
				AddCube(*sim, words);
			else if (cmd == "step")
			{
				EPhysicsUpdateError error = sim->mSystem.Update(cTick, sim->mCollisionSteps, &temp_allocator, &job_system);
				if (error != EPhysicsUpdateError::None)
					Fail("PhysicsSystem::Update reported an error (a buffer was full)");
			}
			else if (cmd == "get")
				reply = Get(*sim);
			else if (cmd == "set")
				Set(*sim, words);
			else if (cmd == "grab")
				AddGrab(*sim, words);
			else if (cmd == "target")
				SetTarget(*sim, words);
			else if (cmd == "release")
				Release(*sim, words);
			else if (cmd == "force")
				reply = Force(*sim, words);
			else
				Fail("unknown command " + cmd);
		}
		if (!reply.empty())
		{
			std::fputs(reply.c_str(), stdout);
			std::fputc('\n', stdout);
			std::fflush(stdout);
		}
	}

	sim.reset();
	UnregisterTypes();
	delete Factory::sInstance;
	Factory::sInstance = nullptr;
	return 0;
}
