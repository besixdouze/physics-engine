// Kill-test harness for Box3D (docs/ROADMAP.md G2.7, docs/spec/ACCEPTANCE.md KT-2 and KT-3).
//
// NOT engine code. A thin shell around Box3D's public API: it builds what the driver
// (tools/comparison/kt/driver.py) asks for, steps, and prints body states as raw float bit
// patterns. The scenes, the rounding, the host loops and every pass rule live in the Python
// driver and judge, once, for all engines. Nothing here applies a force or an impulse: a grabber
// is Box3D's own motor joint (KT-3, "What counts as a grabber on an outside engine").
//
// Candidate "motor" follows Box3D's own mouse grab (samples/sample.cpp, release v0.1.0, MIT
// licence, Erin Catto): a motor joint with a linear spring and a largest spring force. The
// sample's angular friction (maxVelocityTorque) is left out, because a grabber has no angular
// part. Candidate "distance" is the distance joint as a spring with a force range.
//
// Protocol: one command per line on stdin (see tools/comparison/README.md). Only `info`, `world`,
// `get` and `force` answer with one line on stdout.

#include "box3d/box3d.h"

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

// The tick of every kill test: 60 Hz.
#define TICK ( 1.0f / 60.0f )
// "Usually 4" (box3d.h, b3World_Step) and the value of docs/hello.md.
#define DEFAULT_SUB_STEPS 4
// KT-3: "its force limited to 400 N"; "Where the engine's constraint takes spring settings, they
// are 5 Hz and damping ratio 1." Box3D's motor joint takes a frequency and a damping ratio.
#define GRAB_MAX_FORCE 400.0f
#define GRAB_HERTZ 5.0f
#define GRAB_RATIO 1.0f

#define MAX_CUBES 64
#define MAX_GRABS 16
#define MAX_WORDS 32

typedef struct Grab
{
	bool used;
	b3JointId joint;
	bool hasMover;
	b3BodyId mover;
} Grab;

static b3WorldId s_world;
static bool s_hasWorld = false;
static b3BodyId s_cubes[MAX_CUBES];
static bool s_cubeUsed[MAX_CUBES];
static Grab s_grabs[MAX_GRABS];
static b3BodyId s_fixed;
static bool s_hasFixed = false;
static int s_subSteps = DEFAULT_SUB_STEPS;
// 0: no grabber in this world (KT-2). 1: motor joint. 2: distance joint as a spring.
static int s_candidate = 0;
static bool s_kinematicMode = false;

static void Fail( const char* message )
{
	fprintf( stderr, "kt_box3d: %s\n", message );
	exit( 2 );
}

static double Num( char** words, int count, int index )
{
	if ( index >= count )
	{
		Fail( "missing number" );
	}
	char* end = NULL;
	double v = strtod( words[index], &end );
	if ( end == words[index] || *end != 0 )
	{
		Fail( "bad number" );
	}
	return v;
}

static b3Vec3 V3( char** words, int count, int index )
{
	b3Vec3 v = { (float)Num( words, count, index ), (float)Num( words, count, index + 1 ), (float)Num( words, count, index + 2 ) };
	return v;
}

static void Hex( float value )
{
	uint32_t bits;
	memcpy( &bits, &value, sizeof( bits ) );
	printf( " %08x", bits );
}

static void Hex3( b3Vec3 v )
{
	Hex( v.x );
	Hex( v.y );
	Hex( v.z );
}

static int CubeIndex( char** words, int count, int index )
{
	int id = (int)Num( words, count, index );
	if ( id < 0 || id >= MAX_CUBES )
	{
		Fail( "cube id out of range" );
	}
	return id;
}

static int GrabIndex( char** words, int count, int index )
{
	int id = (int)Num( words, count, index );
	if ( id < 0 || id >= MAX_GRABS )
	{
		Fail( "grabber id out of range" );
	}
	return id;
}

static void NewWorld( char** words, int count )
{
	// world gx gy gz mult slop ccd candidate mode
	if ( count < 9 )
	{
		Fail( "world: too few words" );
	}
	if ( s_hasWorld )
	{
		b3DestroyWorld( s_world );
	}
	memset( s_cubeUsed, 0, sizeof( s_cubeUsed ) );
	memset( s_grabs, 0, sizeof( s_grabs ) );
	s_hasFixed = false;

	b3WorldDef def = b3DefaultWorldDef();
	def.gravity = V3( words, count, 1 );
	// "Every solver count the engine has ... at twice its default; at four times."
	// The sub-step count is the only solver count in Box3D's API.
	s_subSteps = DEFAULT_SUB_STEPS * (int)Num( words, count, 4 );
	if ( strcmp( words[5], "default" ) != 0 )
	{
		// B3_LINEAR_SLOP is a constant of the library (constants.h); there is no setting.
		Fail( "Box3D has no setting for the contact slop" );
	}
	const char* continuous = "default(true)";
	if ( strcmp( words[6], "off" ) == 0 )
	{
		def.enableContinuous = false;
		continuous = "false";
	}
	else if ( strcmp( words[6], "on" ) == 0 )
	{
		def.enableContinuous = true;
		continuous = "true";
	}
	else if ( strcmp( words[6], "default" ) != 0 )
	{
		Fail( "unknown ccd setting" );
	}
	if ( strcmp( words[7], "motor" ) == 0 )
	{
		s_candidate = 1;
	}
	else if ( strcmp( words[7], "distance" ) == 0 )
	{
		s_candidate = 2;
	}
	else if ( strcmp( words[7], "none" ) == 0 )
	{
		s_candidate = 0;
	}
	else
	{
		Fail( "unknown candidate" );
	}
	if ( strcmp( words[8], "anchor" ) == 0 )
	{
		s_kinematicMode = false;
	}
	else if ( strcmp( words[8], "kinematic" ) == 0 )
	{
		s_kinematicMode = true;
	}
	else
	{
		Fail( "unknown target mode" );
	}

	s_world = b3CreateWorld( &def );
	s_hasWorld = true;
	printf( "ok dt=%.9g subStepCount=%d enableContinuous=%s linear_slop=%.9g(constant) contactHertz=%.9g "
			"contactDampingRatio=%.9g contactSpeed=%.9g maximumLinearSpeed=%.9g restitutionThreshold=%.9g "
			"world_enableSleep=%d workerCount=%u\n",
			(double)TICK, s_subSteps, continuous, (double)B3_LINEAR_SLOP, (double)def.contactHertz, (double)def.contactDampingRatio,
			(double)def.contactSpeed, (double)def.maximumLinearSpeed, (double)def.restitutionThreshold, (int)def.enableSleep,
			(unsigned)def.workerCount );
	fflush( stdout );
}

static void AddStatic( char** words, int count )
{
	// static hx hy hz px py pz friction restitution
	b3BodyDef bodyDef = b3DefaultBodyDef(); // the default type is static
	bodyDef.position = V3( words, count, 4 );
	b3BodyId body = b3CreateBody( s_world, &bodyDef );
	b3Vec3 h = V3( words, count, 1 );
	b3BoxHull hull = b3MakeBoxHull( h.x, h.y, h.z );
	b3ShapeDef shapeDef = b3DefaultShapeDef();
	shapeDef.baseMaterial.friction = (float)Num( words, count, 7 );
	shapeDef.baseMaterial.restitution = (float)Num( words, count, 8 );
	b3CreateHullShape( body, &shapeDef, &hull.base );
}

static void AddCube( char** words, int count )
{
	// cube id side mass px py pz friction restitution
	int id = CubeIndex( words, count, 1 );
	double side = Num( words, count, 2 );
	b3BodyDef bodyDef = b3DefaultBodyDef();
	bodyDef.type = b3_dynamicBody;
	bodyDef.position = V3( words, count, 4 );
	bodyDef.enableSleep = false; // "sleeping disabled" (KT-2)
	b3BodyId body = b3CreateBody( s_world, &bodyDef );
	b3BoxHull hull = b3MakeCubeHull( (float)( side / 2.0 ) );
	b3ShapeDef shapeDef = b3DefaultShapeDef();
	// Box3D takes a density. mass / side^3 gives the mass asked for, and the hull's own inertia:
	// m s^2 / 6 for a cube.
	shapeDef.density = (float)( Num( words, count, 3 ) / ( side * side * side ) );
	shapeDef.baseMaterial.friction = (float)Num( words, count, 7 );
	shapeDef.baseMaterial.restitution = (float)Num( words, count, 8 );
	b3CreateHullShape( body, &shapeDef, &hull.base );
	s_cubes[id] = body;
	s_cubeUsed[id] = true;
}

static void Get( void )
{
	printf( "s" );
	for ( int i = 0; i < MAX_CUBES; ++i )
	{
		if ( s_cubeUsed[i] == false )
		{
			continue;
		}
		b3Pos p = b3Body_GetPosition( s_cubes[i] );
		b3Quat q = b3Body_GetRotation( s_cubes[i] );
		Hex( (float)p.x );
		Hex( (float)p.y );
		Hex( (float)p.z );
		Hex( q.v.x );
		Hex( q.v.y );
		Hex( q.v.z );
		Hex( q.s );
		Hex3( b3Body_GetLinearVelocity( s_cubes[i] ) );
		Hex3( b3Body_GetAngularVelocity( s_cubes[i] ) );
	}
	printf( "\n" );
	fflush( stdout );
}

static void Set( char** words, int count )
{
	// set id px py pz qx qy qz qw vx vy vz wx wy wz
	// Box3D's setters have no "do not wake" option.
	int id = CubeIndex( words, count, 1 );
	if ( s_cubeUsed[id] == false )
	{
		Fail( "set: unknown cube" );
	}
	b3Pos p = { (float)Num( words, count, 2 ), (float)Num( words, count, 3 ), (float)Num( words, count, 4 ) };
	b3Quat q;
	q.v = V3( words, count, 5 );
	q.s = (float)Num( words, count, 8 );
	b3Body_SetTransform( s_cubes[id], p, q );
	b3Body_SetLinearVelocity( s_cubes[id], V3( words, count, 9 ) );
	b3Body_SetAngularVelocity( s_cubes[id], V3( words, count, 12 ) );
}

static void AddGrab( char** words, int count )
{
	// grab gid cube ax ay az tx ty tz
	if ( s_candidate == 0 )
	{
		Fail( "grab: this world has no grabber candidate" );
	}
	int gid = GrabIndex( words, count, 1 );
	int cube = CubeIndex( words, count, 2 );
	if ( s_cubeUsed[cube] == false )
	{
		Fail( "grab: unknown cube" );
	}
	b3Vec3 anchor = V3( words, count, 3 );
	b3Vec3 target = V3( words, count, 6 );

	Grab grab = { 0 };
	grab.used = true;
	b3MotorJointDef jointDef = b3DefaultMotorJointDef();
	b3Vec3 worldEnd = b3Vec3_zero;
	if ( s_kinematicMode )
	{
		b3BodyDef bodyDef = b3DefaultBodyDef();
		bodyDef.type = b3_kinematicBody;
		bodyDef.position = target;
		bodyDef.enableSleep = false;
		grab.mover = b3CreateBody( s_world, &bodyDef );
		grab.hasMover = true;
		jointDef.base.bodyIdA = grab.mover;
	}
	else
	{
		if ( s_hasFixed == false )
		{
			// One static body at the origin: its local frame is the world frame.
			b3BodyDef bodyDef = b3DefaultBodyDef();
			s_fixed = b3CreateBody( s_world, &bodyDef );
			s_hasFixed = true;
		}
		jointDef.base.bodyIdA = s_fixed;
		worldEnd = target;
	}
	jointDef.base.localFrameA.p = worldEnd;
	jointDef.base.bodyIdB = s_cubes[cube];
	jointDef.base.localFrameB.p = anchor;
	if ( s_candidate == 1 )
	{
		jointDef.linearHertz = GRAB_HERTZ;
		jointDef.linearDampingRatio = GRAB_RATIO;
		jointDef.maxSpringForce = GRAB_MAX_FORCE;
		// Everything else stays at b3DefaultMotorJointDef: no angular spring, no velocity motor.
		grab.joint = b3CreateMotorJoint( s_world, &jointDef );
	}
	else
	{
		b3DistanceJointDef distanceDef = b3DefaultDistanceJointDef();
		distanceDef.base.bodyIdA = jointDef.base.bodyIdA;
		distanceDef.base.bodyIdB = jointDef.base.bodyIdB;
		distanceDef.base.localFrameA.p = worldEnd;
		distanceDef.base.localFrameB.p = anchor;
		// A grabber pulls a point to a point: rest length 0. Box3D raises a length to its
		// smallest one, B3_LINEAR_SLOP (5 mm); the harness asks for 0 and takes what it gets.
		distanceDef.length = 0.0f;
		distanceDef.enableSpring = true;
		distanceDef.hertz = GRAB_HERTZ;
		distanceDef.dampingRatio = GRAB_RATIO;
		distanceDef.lowerSpringForce = -GRAB_MAX_FORCE;
		distanceDef.upperSpringForce = GRAB_MAX_FORCE;
		// Everything else stays at b3DefaultDistanceJointDef: no length limit, no motor.
		grab.joint = b3CreateDistanceJoint( s_world, &distanceDef );
	}
	s_grabs[gid] = grab;
}

static void SetTarget( char** words, int count )
{
	// target gid tx ty tz
	int gid = GrabIndex( words, count, 1 );
	if ( s_grabs[gid].used == false )
	{
		Fail( "target: unknown grabber" );
	}
	b3Vec3 target = V3( words, count, 2 );
	if ( s_grabs[gid].hasMover )
	{
		b3WorldTransform xf;
		xf.p = target;
		xf.q = b3Quat_identity;
		b3Body_SetTargetTransform( s_grabs[gid].mover, xf, TICK, true );
	}
	else
	{
		b3Transform frame;
		frame.p = target;
		frame.q = b3Quat_identity;
		b3Joint_SetLocalFrameA( s_grabs[gid].joint, frame );
	}
}

static void Release( char** words, int count )
{
	int gid = GrabIndex( words, count, 1 );
	if ( s_grabs[gid].used == false )
	{
		Fail( "release: unknown grabber" );
	}
	b3DestroyJoint( s_grabs[gid].joint, true );
	if ( s_grabs[gid].hasMover )
	{
		b3DestroyBody( s_grabs[gid].mover );
	}
	s_grabs[gid].used = false;
}

static void Force( char** words, int count )
{
	int gid = GrabIndex( words, count, 1 );
	if ( s_grabs[gid].used == false )
	{
		Fail( "force: unknown grabber" );
	}
	printf( "f" );
	Hex3( b3Joint_GetConstraintForce( s_grabs[gid].joint ) );
	printf( "\n" );
	fflush( stdout );
}

static void Info( void )
{
	b3Version version = b3GetVersion();
	b3WorldDef worldDef = b3DefaultWorldDef();
	b3BodyDef bodyDef = b3DefaultBodyDef();
	printf( "info engine=Box3D version=%d.%d.%d real=%s default_subStepCount=%d linear_slop=%.9g(constant,no_setting) "
			"default_enableContinuous=%d body_linearDamping=%.9g body_angularDamping=%.9g body_isBullet_default=%d "
			"body_allowFastRotation=%d body_enableContactRecycling=%d friction_combine=sqrt(f1*f2) restitution_combine=max "
			"grab_spring_form=frequency_and_damping_ratio grab_hertz=%.9g grab_ratio=%.9g grab_max_force=%.9g "
			"joint_force_unit=N(b3Joint_GetConstraintForce) threads=1 workerCount_default=%u\n",
			version.major, version.minor, version.revision,
#if defined( BOX3D_DOUBLE_PRECISION )
			"f64_positions",
#else
			"f32",
#endif
			DEFAULT_SUB_STEPS, (double)B3_LINEAR_SLOP, (int)worldDef.enableContinuous, (double)bodyDef.linearDamping,
			(double)bodyDef.angularDamping, (int)bodyDef.isBullet, (int)bodyDef.allowFastRotation, (int)bodyDef.enableContactRecycling,
			(double)GRAB_HERTZ, (double)GRAB_RATIO, (double)GRAB_MAX_FORCE, (unsigned)worldDef.workerCount );
	fflush( stdout );
}

int main( void )
{
	static char line[4096];
	while ( fgets( line, sizeof( line ), stdin ) != NULL )
	{
		char* words[MAX_WORDS];
		int count = 0;
		for ( char* word = strtok( line, " \t\r\n" ); word != NULL && count < MAX_WORDS; word = strtok( NULL, " \t\r\n" ) )
		{
			words[count++] = word;
		}
		if ( count == 0 )
		{
			continue;
		}
		const char* cmd = words[0];
		if ( strcmp( cmd, "info" ) == 0 )
		{
			Info();
		}
		else if ( strcmp( cmd, "world" ) == 0 )
		{
			NewWorld( words, count );
		}
		else if ( strcmp( cmd, "quit" ) == 0 )
		{
			break;
		}
		else
		{
			if ( s_hasWorld == false )
			{
				Fail( "no world yet" );
			}
			if ( strcmp( cmd, "static" ) == 0 )
			{
				AddStatic( words, count );
			}
			else if ( strcmp( cmd, "cube" ) == 0 )
			{
				AddCube( words, count );
			}
			else if ( strcmp( cmd, "step" ) == 0 )
			{
				b3World_Step( s_world, TICK, s_subSteps );
			}
			else if ( strcmp( cmd, "get" ) == 0 )
			{
				Get();
			}
			else if ( strcmp( cmd, "set" ) == 0 )
			{
				Set( words, count );
			}
			else if ( strcmp( cmd, "grab" ) == 0 )
			{
				AddGrab( words, count );
			}
			else if ( strcmp( cmd, "target" ) == 0 )
			{
				SetTarget( words, count );
			}
			else if ( strcmp( cmd, "release" ) == 0 )
			{
				Release( words, count );
			}
			else if ( strcmp( cmd, "force" ) == 0 )
			{
				Force( words, count );
			}
			else
			{
				Fail( "unknown command" );
			}
		}
	}
	if ( s_hasWorld )
	{
		b3DestroyWorld( s_world );
	}
	return 0;
}
