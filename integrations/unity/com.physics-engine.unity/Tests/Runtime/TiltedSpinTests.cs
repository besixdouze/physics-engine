// The Unity part of AT-05-01 (gate item G5.1; docs/spec/ACCEPTANCE.md section 3, Phase 5): a scene driven by
// the library, with bodies in a known tilted spin, against values worked out by Unity's own Quaternion
// and Vector3 maths. 60 Hz, tolerance 1e-5, as the acceptance text says.
//
// The motion is known because every body is a ball of even density with its centre away from the
// body's origin: its three moments are equal, so without gravity the angular velocity w is constant, the
// centre of mass moves in a straight line, and the origin goes round it. In Unity's terms:
//     R(t) = AngleAxis(|w| t, w) * R(0)
//     centre(t) = centre(0) + t (v + Cross(w, R(0) * c))
//     origin(t) = centre(t) - R(t) * c
// where c is the centre of the ball in the body and v the velocity given to the origin. The formulas use
// Unity's own operators only, so a sign that is wrong on the way in or out of the library shows.
//
// The spins are slow, at most 1.04 rad/s. The engine turns a body by 2 atan(a / 2) where a is meant
// (docs/spec/MATH.md 3.3), which is too little by (w h)^2 / 12 of the angle: 1.6e-6 rad in the 60 ticks
// at that speed, but 4e-3 rad at 14 rad/s. The formulas above are the exact motion and the tolerance is
// the one of the acceptance text, so the speed is what gives way. The error of the turn itself is
// AT-03-04's subject, not this test's.
//
// The formulas alone pass a library that converts nothing at all, because free motion looks the same in
// a mirror (tried on a throwaway library). So the test also builds the same scene in a world with the
// engine's own axes, mirrors the numbers itself, and asks for the same state hash after every tick. The
// Rust test at_05_01_a_unity_world_is_the_mirror_of_an_engine_world does that with every kind of shape.

using System.Collections;
using NUnit.Framework;
using UnityEngine;
using UnityEngine.TestTools;

namespace PhysicsEngine.Tests
{
    public class TiltedSpinTests
    {
        const float Tolerance = 1e-5f;
        const int Bodies = 64;
        const int Ticks = 60;
        // Small lengths: the gap between two floats at 0.5 is 3e-8, and 240 substeps may each lose half
        // of one. At 4 m the same would be 1e-4, ten times the tolerance.
        const float Reach = 0.2f;
        // Of each component, in rad/s; see the top of the file.
        const float Spinning = 0.6f;
        // 60 Hz as the engine's own tests and a server have it. 1f / 60f is 16666668 ns.
        const ulong SixtyHertz = 16666667;

        float fixedDeltaTime;

        [SetUp]
        public void SixtyTicksASecond()
        {
            fixedDeltaTime = Time.fixedDeltaTime;
            Time.fixedDeltaTime = 1f / 60f;
        }

        [TearDown]
        public void AsItWas()
        {
            Time.fixedDeltaTime = fixedDeltaTime;
        }

        struct Spin
        {
            public Vector3 origin, velocity, angular, center;
            public Quaternion rotation;
            public float radius, mass;

            public Vector3 CenterVelocity()
            {
                return velocity + Vector3.Cross(angular, rotation * center);
            }

            Quaternion Turn(double seconds, float sign)
            {
                // Whole turns are taken off in double: AngleAxis takes degrees as a float.
                double degrees = (angular.magnitude * seconds * 180.0 / System.Math.PI) % 360.0;
                return Quaternion.AngleAxis(sign * (float)degrees, angular.normalized);
            }

            public Quaternion RotationAt(double seconds)
            {
                return Turn(seconds, 1f) * rotation;
            }

            /// <summary>What a library would show that converts the angular velocity as an ordinary vector,
            /// in and out: (x, y, -z) is the right value with its sign turned round.</summary>
            public Quaternion RotationIfSpinWereAVector(double seconds)
            {
                return Turn(seconds, -1f) * rotation;
            }

            /// <summary>The same for a rotation converted as (x, y, -z, w): the inverse of the right one.
            /// At the start nothing shows, because the rule undoes itself on the way out.</summary>
            public Quaternion RotationIfItsRuleWereNaive(double seconds)
            {
                return rotation * Turn(seconds, -1f);
            }

            public Vector3 OriginAt(double seconds)
            {
                Vector3 moved = origin + rotation * center + CenterVelocity() * (float)seconds;
                return moved - RotationAt(seconds) * center;
            }
        }

        static Vector3 Vector(System.Random random, float size)
        {
            float One() => (float)(2.0 * random.NextDouble() - 1.0) * size;
            return new Vector3(One(), One(), One());
        }

        static Quaternion Rotation(System.Random random)
        {
            while (true)
            {
                Vector3 v = Vector(random, 1f);
                float w = (float)(2.0 * random.NextDouble() - 1.0);
                float squared = v.sqrMagnitude + w * w;
                if (squared > 0.01f && squared <= 1f)
                {
                    float length = Mathf.Sqrt(squared);
                    return new Quaternion(v.x / length, v.y / length, v.z / length, w / length);
                }
            }
        }

        /// <summary>The largest difference of a component; of two rotations, q and -q being one.</summary>
        static float Off(Vector3 a, Vector3 b)
        {
            Vector3 d = a - b;
            return Mathf.Max(Mathf.Abs(d.x), Mathf.Abs(d.y), Mathf.Abs(d.z));
        }

        static float Off(Quaternion a, Quaternion b)
        {
            float sign = Quaternion.Dot(a, b) < 0f ? -1f : 1f;
            return Mathf.Max(
                Mathf.Abs(a.x - sign * b.x), Mathf.Abs(a.y - sign * b.y), Mathf.Abs(a.z - sign * b.z),
                Mathf.Abs(a.w - sign * b.w));
        }

        // Catches: the rule (x, y, -z, w) for a rotation; an angular velocity converted as an ordinary vector; a
        // velocity of the origin taken for that of the centre of mass; degrees for radians; a Transform that
        // is a tick behind the library, or is written once and not every tick; a component that forgets a
        // number on its way to the library; a library that converts nothing (the state hash).
        // Negative checks (N-oracle): what a library with one of the two naive rules would show must be off by
        // more than 1,000 times the tolerance for every body; the scene with its numbers not mirrored must
        // have another hash than the mirrored one.
        [UnityTest]
        public IEnumerator AT_05_01_ASceneOfTiltedSpinsFollowsUnitysOwnMaths()
        {
            var worldObject = new GameObject("world");
            worldObject.SetActive(false);
            var world = worldObject.AddComponent<PhysWorldBehaviour>();
            world.gravity = Vector3.zero;
            world.tickNanos = SixtyHertz;
            worldObject.SetActive(true);

            var random = new System.Random(501);
            var spins = new Spin[Bodies];
            var bodies = new PhysBodyBehaviour[Bodies];
            var poses = new Pose[Bodies];
            for (int k = 0; k < Bodies; k++)
            {
                // One struct, then its numbers go to the component.
                Spin s = spins[k] = new Spin
                {
                    origin = Vector(random, Reach),
                    rotation = Rotation(random),
                    velocity = Vector(random, Reach),
                    angular = Vector(random, Spinning),
                    center = Vector(random, Reach),
                    radius = 0.1f + 0.2f * (float)random.NextDouble(),
                    mass = 0.1f + 50f * (float)random.NextDouble(),
                };
                var made = new GameObject("body " + k);
                made.SetActive(false);
                made.transform.SetPositionAndRotation(s.origin, s.rotation);
                // As the component reads it: Unity may change a last bit when a pose is set.
                poses[k] = new Pose(made.transform.position, made.transform.rotation);
                var body = bodies[k] = made.AddComponent<PhysBodyBehaviour>();
                body.world = world;
                body.mass = s.mass;
                body.linearVelocity = s.velocity;
                body.angularVelocity = s.angular;
                body.shapes.Add(new PhysShapeSettings
                {
                    kind = PhysShapeKind.Sphere,
                    size = new Vector3(s.radius, 0f, 0f),
                    localPosition = s.center,
                    localRotation = Quaternion.identity,
                    density = 1000f,
                });
                made.SetActive(true);
            }

            const double tickSeconds = SixtyHertz * 1e-9;
            foreach (Spin s in spins)
            {
                float asVector = 0f, naive = 0f;
                for (int tick = 1; tick <= Ticks; tick++)
                {
                    double seconds = tick * tickSeconds;
                    Quaternion right = s.RotationAt(seconds);
                    asVector = Mathf.Max(asVector, Off(right, s.RotationIfSpinWereAVector(seconds)));
                    naive = Mathf.Max(naive, Off(right, s.RotationIfItsRuleWereNaive(seconds)));
                }
                Assert.Greater(asVector, 1000f * Tolerance, "N-oracle: the spin as an ordinary vector");
                Assert.Greater(naive, 1000f * Tolerance, "N-oracle: the rotation by the naive rule");
            }

            ulong mirror = InTheEnginesAxes(world, spins, poses, true);
            ulong unmirrored = InTheEnginesAxes(world, spins, poses, false);
            Assert.AreNotEqual(HashOf(mirror), HashOf(unmirrored), "N-oracle: a library that converts nothing");
            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(unmirrored));
            Assert.AreEqual(HashOf(mirror), world.World.StateHash(), "the scene, mirrored by the test");

            ulong first = world.World.Tick;
            float worstPosition = 0f, worstRotation = 0f, worstSpin = 0f, worstSpeed = 0f;
            for (int tick = 1; tick <= Ticks; tick++)
            {
                yield return new WaitForFixedUpdate();
                Assert.AreEqual(PhysStatus.Ok, world.Status);
                Assert.AreEqual(first + (ulong)tick, world.World.Tick, "one step in every FixedUpdate");
                Step(mirror);
                Assert.AreEqual(HashOf(mirror), world.World.StateHash(), "the state after tick " + tick);
                double seconds = tick * tickSeconds;
                for (int k = 0; k < Bodies; k++)
                {
                    Transform seen = bodies[k].transform;
                    PhysBodyState state = bodies[k].State;
                    worstPosition = Mathf.Max(worstPosition, Off(seen.position, spins[k].OriginAt(seconds)));
                    worstRotation = Mathf.Max(worstRotation, Off(seen.rotation, spins[k].RotationAt(seconds)));
                    worstSpin = Mathf.Max(worstSpin, Off(state.angularVelocity, spins[k].angular));
                    worstSpeed = Mathf.Max(worstSpeed, Off(state.linearVelocity, spins[k].CenterVelocity()));
                }
            }
            Debug.Log("AT-05-01 in Unity: " + Bodies + " bodies, " + Ticks + " ticks; largest difference: position "
                + worstPosition + ", rotation " + worstRotation + ", angular velocity " + worstSpin
                + ", velocity " + worstSpeed + " (allowed " + Tolerance + ")");
            Assert.LessOrEqual(worstPosition, Tolerance, "Transform.position");
            Assert.LessOrEqual(worstRotation, Tolerance, "Transform.rotation");
            Assert.LessOrEqual(worstSpin, Tolerance, "the reported angular velocity");
            Assert.LessOrEqual(worstSpeed, Tolerance, "the reported velocity of the centre of mass");

            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(mirror));
            foreach (PhysBodyBehaviour body in bodies)
            {
                Object.Destroy(body.gameObject);
            }
            yield return null;
            Object.Destroy(worldObject);
            yield return null;
        }

        /// <summary>The same scene in a world with the engine's own axes. Mirrored: by this method, with the
        /// table of docs/spec/FFI.md 9, so that the library has nothing to convert. Not mirrored: what a
        /// library that converts nothing would make of the scene.</summary>
        static unsafe ulong InTheEnginesAxes(PhysWorldBehaviour like, Spin[] spins, Pose[] poses, bool mirrored)
        {
            Vector3 Ordinary(Vector3 v) => mirrored ? new Vector3(v.x, v.y, -v.z) : v;
            Vector3 Axial(Vector3 w) => mirrored ? new Vector3(-w.x, -w.y, w.z) : w;
            Quaternion Turned(Quaternion q) => mirrored ? new Quaternion(-q.x, -q.y, q.z, q.w) : q;

            var worldDesc = new PhysWorldDesc
            {
                structSize = (uint)sizeof(PhysWorldDesc),
                convention = PhysConvention.Engine,
                tickNanos = SixtyHertz,
                substeps = like.substeps,
                gravity = Ordinary(like.gravity),
                maxBodies = Bodies,
                maxShapes = Bodies,
                maxAssets = 1,
                maxPairs = Bodies * Bodies,
            };
            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_create(Native.AbiVersion, worldDesc, out ulong world));
            for (int k = 0; k < Bodies; k++)
            {
                var bodyDesc = new PhysBodyDesc
                {
                    structSize = (uint)sizeof(PhysBodyDesc),
                    bodyType = PhysBodyType.Dynamic,
                    position = Ordinary(poses[k].position),
                    rotation = Turned(poses[k].rotation),
                    linearVelocity = Ordinary(spins[k].velocity),
                    angularVelocity = Axial(spins[k].angular),
                    gravityScale = 1f,
                    mass = spins[k].mass,
                    enabled = 1,
                };
                var shapeDesc = new PhysShapeDesc
                {
                    structSize = (uint)sizeof(PhysShapeDesc),
                    kind = PhysShapeKind.Sphere,
                    size = new Vector3(spins[k].radius, 0f, 0f),
                    localPosition = Ordinary(spins[k].center),
                    localRotation = Turned(Quaternion.identity),
                    density = 1000f,
                };
                Assert.AreEqual(PhysStatus.Ok, Native.phys_body_create(world, bodyDesc, out ulong body));
                Assert.AreEqual(PhysStatus.Ok, Native.phys_shape_create(world, body, shapeDesc, out _));
            }
            return world;
        }

        static unsafe void Step(ulong world)
        {
            var report = new PhysStepReport { structSize = (uint)sizeof(PhysStepReport) };
            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_step(world, ref report));
        }

        static ulong HashOf(ulong world)
        {
            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_state_hash(world, out ulong hash));
            return hash;
        }

        // The Unity part of AT-05-04 (proposed, docs/research/BRIEF_CHANGES.md BC-57; PLAN.md section 6).
        // Catches: a component that drops the mass, sends it in another place, or sends 0 when the user left
        // the default of 1 kg, which is Rigidbody's; a mass that is not sent again when it is changed.
        // The world of the components and a world built by hand through Native, with the same numbers, must
        // have the same state hash. The component's tick is left at its default, so the hash also holds the
        // rule for that: Time.fixedDeltaTime to the nearest nanosecond.
        // Negative check (N-oracle): with another mass the hash is another.
        [UnityTest]
        public IEnumerator AT_05_04_TheMassOfTheComponentIsTheMassOfTheBody()
        {
            foreach (float mass in new[] { -1f, 0f, 0.25f, 80f })
            {
                var worldObject = new GameObject("world");
                worldObject.SetActive(false);
                var world = worldObject.AddComponent<PhysWorldBehaviour>();
                worldObject.SetActive(true);
                var made = new GameObject("body");
                made.SetActive(false);
                var body = made.AddComponent<PhysBodyBehaviour>();
                body.world = world;
                // -1: the default is left as it is.
                float expected = mass < 0f ? 1f : mass;
                if (mass >= 0f)
                {
                    body.mass = mass;
                }
                body.shapes.Add(new PhysShapeSettings
                {
                    kind = PhysShapeKind.Box,
                    size = new Vector3(0.5f, 1f, 1.5f),
                    localPosition = new Vector3(0.1f, 0.2f, 0.3f),
                    localRotation = Quaternion.identity,
                    density = 700f,
                });
                made.SetActive(true);

                ulong seen = world.World.StateHash();
                Assert.AreEqual(ByHand(world, expected), seen, "a mass of " + expected);
                Assert.AreNotEqual(ByHand(world, expected + 1f), seen, "N-oracle: another mass");
                Assert.AreEqual(PhysStatus.Ok, body.SetMass(7f));
                Assert.AreEqual(ByHand(world, 7f), world.World.StateHash(), "a mass set later");

                Object.Destroy(made);
                yield return null;
                Object.Destroy(worldObject);
                yield return null;
            }
        }

        static unsafe ulong ByHand(PhysWorldBehaviour like, float mass)
        {
            var worldDesc = new PhysWorldDesc
            {
                structSize = (uint)sizeof(PhysWorldDesc),
                convention = PhysConvention.Unity,
                tickNanos = (ulong)System.Math.Round((double)Time.fixedDeltaTime * 1e9),
                substeps = like.substeps,
                gravity = like.gravity,
                maxBodies = 4,
                maxShapes = 4,
                maxAssets = 1,
                maxPairs = 16,
            };
            var bodyDesc = new PhysBodyDesc
            {
                structSize = (uint)sizeof(PhysBodyDesc),
                bodyType = PhysBodyType.Dynamic,
                rotation = Quaternion.identity,
                gravityScale = 1f,
                mass = mass,
                enabled = 1,
            };
            var shapeDesc = new PhysShapeDesc
            {
                structSize = (uint)sizeof(PhysShapeDesc),
                kind = PhysShapeKind.Box,
                size = new Vector3(0.5f, 1f, 1.5f),
                localPosition = new Vector3(0.1f, 0.2f, 0.3f),
                localRotation = Quaternion.identity,
                density = 700f,
            };
            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_create(Native.AbiVersion, worldDesc, out ulong world));
            Assert.AreEqual(PhysStatus.Ok, Native.phys_body_create(world, bodyDesc, out ulong body));
            Assert.AreEqual(PhysStatus.Ok, Native.phys_shape_create(world, body, shapeDesc, out _));
            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_state_hash(world, out ulong hash));
            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(world));
            return hash;
        }
    }
}
