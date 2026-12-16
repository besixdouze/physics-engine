// The second Unity part of AT-05-01 (gate item G5.1): the motion a player sees is the library's, and not one
// that C# worked out (finding M1 of the Phase 5 test review; D-049).
//
// The scene of TiltedSpinTests has a solution in closed form, so a component that computes it and never reads
// the library's poses passes there. This scene has none: boxes with three different moments that tumble under
// gravity and damping, get pushes off their centre and change their mass while they fly. The same commands go,
// tick for tick, to a second world, the reference. It is made and stepped by this file alone, through its own
// DllImport declarations and not through the package's Native, with the engine's own axes and numbers that
// this file mirrors. After every tick both must hold the same state, and the Transforms must show it.
//
// Half of the pushes and new masses do not go through the package either: this file gives them to the library
// with the body's handle. So a C# layer that integrates the motion by itself, however well, does not know of
// them; and one that copies the library's state before a tick and computes that tick by itself is held to the
// last bit of every number.

using System.Collections;
using System.Runtime.InteropServices;
using NUnit.Framework;
using UnityEngine;
using UnityEngine.TestTools;

namespace PhysicsEngine.Tests
{
    public unsafe class PushedSceneTests
    {
        // AT-05-01's tolerance, for the Transforms only: Unity may change a last bit of a pose that is set.
        const float Tolerance = 1e-5f;
        const int Bodies = 24;
        const int Ticks = 120;
        const ulong SixtyHertz = 16666667;

        // This file's own way into the library.
        static class Direct
        {
            const string Library = "phys_ffi";

            [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
            public static extern uint phys_world_create(uint abiVersion, PhysWorldDesc* desc, ulong* world);

            [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
            public static extern uint phys_world_destroy(ulong world);

            [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
            public static extern uint phys_world_step(ulong world, PhysStepReport* report);

            [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
            public static extern uint phys_world_state_hash(ulong world, ulong* hash);

            [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
            public static extern uint phys_body_create(ulong world, PhysBodyDesc* desc, ulong* body);

            [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
            public static extern uint phys_body_set_mass(ulong world, ulong body, float mass);

            [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
            public static extern uint phys_body_apply_impulse(
                ulong world, ulong body, Vector3* impulse, Vector3* point);

            [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
            public static extern uint phys_shape_create(
                ulong world, ulong body, PhysShapeDesc* desc, ulong* shape);

            [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
            public static extern uint phys_bodies_copy_states(
                ulong world, PhysBodyState* states, uint capacity, uint stride, uint* count);
        }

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

        // The table of docs/spec/FFI.md 9, written here again; the same there and back.
        static Vector3 Ordinary(Vector3 v) => new Vector3(v.x, v.y, -v.z);
        static Vector3 Axial(Vector3 w) => new Vector3(-w.x, -w.y, w.z);
        static Quaternion Turned(Quaternion q) => new Quaternion(-q.x, -q.y, q.z, q.w);

        static Vector3 Vector(System.Random random, float size)
        {
            float One() => (float)(2.0 * random.NextDouble() - 1.0) * size;
            return new Vector3(One(), One(), One());
        }

        static float Between(System.Random random, float low, float high)
        {
            return low + (high - low) * (float)random.NextDouble();
        }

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

        static ulong HashOf(ulong world)
        {
            ulong hash = 0;
            Assert.AreEqual(0u, Direct.phys_world_state_hash(world, &hash), "phys_world_state_hash");
            return hash;
        }

        static PhysBodyState[] StatesOf(ulong world)
        {
            var states = new PhysBodyState[Bodies];
            uint count = 0;
            fixed (PhysBodyState* to = states)
            {
                uint status = Direct.phys_bodies_copy_states(world, to, Bodies, 64, &count);
                Assert.AreEqual(0u, status, "phys_bodies_copy_states");
            }
            Assert.AreEqual((uint)Bodies, count, "phys_bodies_copy_states");
            return states;
        }

        static void Push(ulong world, ulong body, Vector3 impulse, Vector3 point)
        {
            Assert.AreEqual(0u, Direct.phys_body_apply_impulse(world, body, &impulse, &point), "a push");
        }

        static ulong Reference(PhysWorldBehaviour like)
        {
            var desc = new PhysWorldDesc
            {
                structSize = 48,
                convention = PhysConvention.Engine,
                tickNanos = SixtyHertz,
                substeps = like.substeps,
                gravity = Ordinary(like.gravity),
                maxBodies = Bodies,
                maxShapes = Bodies,
                maxAssets = 1,
                maxPairs = Bodies * Bodies,
            };
            ulong world = 0;
            Assert.AreEqual(0u, Direct.phys_world_create(1u << 16, &desc, &world), "phys_world_create");
            return world;
        }

        static ulong ReferenceBody(ulong world, Pose pose, PhysBodyBehaviour like)
        {
            var bodyDesc = new PhysBodyDesc
            {
                structSize = 88,
                bodyType = PhysBodyType.Dynamic,
                position = Ordinary(pose.position),
                rotation = Turned(pose.rotation),
                linearVelocity = Ordinary(like.linearVelocity),
                angularVelocity = Axial(like.angularVelocity),
                gravityScale = like.gravityScale,
                linearDamping = like.linearDamping,
                angularDamping = like.angularDamping,
                mass = like.mass,
                enabled = 1,
            };
            PhysShapeSettings box = like.shapes[0];
            var shapeDesc = new PhysShapeDesc
            {
                structSize = 64,
                kind = PhysShapeKind.Box,
                size = box.size,
                localPosition = Ordinary(box.localPosition),
                localRotation = Turned(box.localRotation),
                density = box.density,
            };
            ulong body = 0, shape = 0;
            Assert.AreEqual(0u, Direct.phys_body_create(world, &bodyDesc, &body), "phys_body_create");
            Assert.AreEqual(0u, Direct.phys_shape_create(world, body, &shapeDesc, &shape), "phys_shape_create");
            return body;
        }

        // Catches: a component that moves the Transforms by formulas of its own, or with an integrator of its
        // own, while the library runs beside it for the hash alone; one that steps a world of its own and
        // shows the poses of another; a push that does not reach the library, or whose impulse or point is
        // converted twice or not at all; a mass that stays in C#; a Transform one tick late.
        // Negative checks (N-oracle): the motion that the closed form of TiltedSpinTests gives for the same
        // start is more than 1,000 times the tolerance away, for every body; a world that does not get the
        // commands of the last tick has another hash. N-mutation, in the plan fix run: five C# layers that
        // compute the motion, or a part of it, fail here (docs/phases/phase-05/PLAN.md section 17).
        [UnityTest]
        public IEnumerator AT_05_01_ThePushedSceneMovesAsTheLibrarySays()
        {
            var worldObject = new GameObject("world");
            worldObject.SetActive(false);
            var world = worldObject.AddComponent<PhysWorldBehaviour>();
            world.gravity = new Vector3(0.5f, -2f, 1f);
            world.tickNanos = SixtyHertz;
            worldObject.SetActive(true);
            // First of all, the package: while it is a stub this throws, and the library, a stub too whose
            // panic would end the editor, is never called.
            ulong seenWorld = world.World.Handle;

            var random = new System.Random(502);
            var bodies = new PhysBodyBehaviour[Bodies];
            var poses = new Pose[Bodies];
            var twins = new ulong[Bodies];
            ulong reference = Reference(world);
            for (int k = 0; k < Bodies; k++)
            {
                var made = new GameObject("body " + k);
                made.SetActive(false);
                made.transform.SetPositionAndRotation(
                    Vector(random, 2f), Quaternion.Euler(Vector(random, 180f)));
                poses[k] = new Pose(made.transform.position, made.transform.rotation);
                var body = bodies[k] = made.AddComponent<PhysBodyBehaviour>();
                body.world = world;
                body.mass = Between(random, 0.5f, 20f);
                body.linearVelocity = Vector(random, 1f);
                body.angularVelocity = Vector(random, 6f);
                body.gravityScale = Between(random, 0.5f, 1.5f);
                body.linearDamping = Between(random, 0f, 0.2f);
                body.angularDamping = Between(random, 0f, 0.2f);
                body.shapes.Add(new PhysShapeSettings
                {
                    kind = PhysShapeKind.Box,
                    size = new Vector3(
                        Between(random, 0.1f, 0.2f), Between(random, 0.3f, 0.5f), Between(random, 0.6f, 1f)),
                    localPosition = Vector(random, 0.3f),
                    localRotation = Quaternion.Euler(Vector(random, 180f)),
                    density = 1000f,
                });
                made.SetActive(true);
                twins[k] = ReferenceBody(reference, poses[k], body);
            }
            Assert.AreEqual(HashOf(reference), HashOf(seenWorld), "the scene, mirrored by the test");
            Assert.AreEqual(HashOf(reference), world.World.StateHash(), "the hash the package gives");

            float worstPosition = 0f, worstRotation = 0f;
            int pushes = 0, masses = 0;
            for (int tick = 1; tick <= Ticks; tick++)
            {
                ulong before = HashOf(reference);
                // Two bodies get a push and one a new mass, by turns through the package and past it.
                for (int n = 0; n < 2; n++)
                {
                    int k = random.Next(Bodies);
                    Vector3 impulse = Vector(random, 3f);
                    Vector3 point = bodies[k].transform.position + Vector(random, 1f);
                    if ((tick + n) % 2 == 0)
                    {
                        Assert.AreEqual(
                            PhysStatus.Ok, world.World.ApplyImpulse(bodies[k].Handle, impulse, point));
                    }
                    else
                    {
                        Push(seenWorld, bodies[k].Handle, impulse, point);
                    }
                    Push(reference, twins[k], Ordinary(impulse), Ordinary(point));
                    pushes++;
                }
                if (tick % 3 == 0)
                {
                    int k = random.Next(Bodies);
                    float mass = Between(random, 0.5f, 20f);
                    if (tick % 2 == 0)
                    {
                        Assert.AreEqual(PhysStatus.Ok, bodies[k].SetMass(mass));
                    }
                    else
                    {
                        Assert.AreEqual(0u, Direct.phys_body_set_mass(seenWorld, bodies[k].Handle, mass));
                    }
                    Assert.AreEqual(0u, Direct.phys_body_set_mass(reference, twins[k], mass));
                    masses++;
                }
                Assert.AreNotEqual(before, HashOf(reference), "N-oracle: the commands change the state");

                yield return new WaitForFixedUpdate();
                Assert.AreEqual(PhysStatus.Ok, world.Status);
                StepReference(reference, (ulong)tick);
                Assert.AreEqual(HashOf(reference), HashOf(seenWorld), "the state after tick " + tick);

                PhysBodyState[] wanted = StatesOf(reference);
                for (int k = 0; k < Bodies; k++)
                {
                    // Slots are in the order of creation here, so record k is body k.
                    Assert.AreEqual(twins[k], wanted[k].body, "the order of the records");
                    Vector3 position = Ordinary(wanted[k].position);
                    Quaternion rotation = Turned(wanted[k].rotation);
                    PhysBodyState state = bodies[k].State;
                    string at = "body " + k + " after tick " + tick;
                    Assert.AreEqual(bodies[k].Handle, state.body, at);
                    // To the bit: what the component shows is what the library said, and not nearly that.
                    // `Equals` compares every number; `==` of Unity allows a difference.
                    Assert.IsTrue(position.Equals(state.position), at + ": State.position");
                    Assert.IsTrue(rotation.Equals(state.rotation), at + ": State.rotation");
                    Assert.IsTrue(
                        Ordinary(wanted[k].linearVelocity).Equals(state.linearVelocity),
                        at + ": State.linearVelocity");
                    Assert.IsTrue(
                        Axial(wanted[k].angularVelocity).Equals(state.angularVelocity),
                        at + ": State.angularVelocity");
                    Transform seen = bodies[k].transform;
                    worstPosition = Mathf.Max(worstPosition, Off(seen.position, position));
                    worstRotation = Mathf.Max(worstRotation, Off(seen.rotation, rotation));
                }
            }
            Debug.Log("AT-05-01 in Unity, pushed: " + Bodies + " bodies, " + Ticks + " ticks, " + pushes
                + " pushes, " + masses + " new masses; largest difference between a Transform and the library: "
                + "position " + worstPosition + ", rotation " + worstRotation + " (allowed " + Tolerance + ")");
            Assert.LessOrEqual(worstPosition, Tolerance, "Transform.position");
            Assert.LessOrEqual(worstRotation, Tolerance, "Transform.rotation");

            // N-oracle: the closed form, from the same start, is somewhere else altogether.
            const double seconds = Ticks * (SixtyHertz * 1e-9);
            for (int k = 0; k < Bodies; k++)
            {
                Vector3 c = bodies[k].shapes[0].localPosition, w = bodies[k].angularVelocity;
                Quaternion start = poses[k].rotation;
                double degrees = (w.magnitude * seconds * 180.0 / System.Math.PI) % 360.0;
                Quaternion turned = Quaternion.AngleAxis((float)degrees, w.normalized) * start;
                Vector3 moved = poses[k].position + start * c
                    + (bodies[k].linearVelocity + Vector3.Cross(w, start * c)) * (float)seconds - turned * c;
                Assert.Greater(Off(bodies[k].transform.position, moved), 1000f * Tolerance, "N-oracle: body " + k);
            }

            Assert.AreEqual(0u, Direct.phys_world_destroy(reference), "phys_world_destroy");
            foreach (PhysBodyBehaviour body in bodies)
            {
                Object.Destroy(body.gameObject);
            }
            yield return null;
            Object.Destroy(worldObject);
            yield return null;
        }

        static void StepReference(ulong world, ulong tick)
        {
            var report = new PhysStepReport { structSize = 32 };
            Assert.AreEqual(0u, Direct.phys_world_step(world, &report), "phys_world_step");
            Assert.AreEqual(tick, report.tick, "the tick of the reference");
        }

        // Catches: a world made with another tick than Unity's, so that it runs at another speed than the rest
        // of the game and nobody is told (PLAN.md section 8, "The tick"; finding m8 of the test review).
        // Negative check (N-oracle): 1,000 ns away from Unity's step the world is made.
        [UnityTest]
        public IEnumerator AT_05_01_ATickThatIsNotUnitysIsRefused()
        {
            const long unity = 16666668;
            foreach (long off in new long[] { -1001, 1001, 8000000, -1000, 0, 1000 })
            {
                var worldObject = new GameObject("world");
                worldObject.SetActive(false);
                var world = worldObject.AddComponent<PhysWorldBehaviour>();
                world.tickNanos = (ulong)(unity + off);
                bool allowed = off >= -1000 && off <= 1000;
                if (!allowed)
                {
                    // Awake may make the world or leave it to the first use: the refusal comes with the first
                    // use at the latest, and one line in the console is allowed before it.
                    LogAssert.ignoreFailingMessages = true;
                }
                worldObject.SetActive(true);
                if (allowed)
                {
                    Assert.AreNotEqual(0ul, world.World.Handle, "N-oracle: a tick " + off + " ns away");
                    yield return new WaitForFixedUpdate();
                    Assert.AreEqual(PhysStatus.Ok, world.Status, "N-oracle: a tick " + off + " ns away");
                }
                else
                {
                    var refused = Assert.Throws<PhysException>(
                        () => { PhysWorld made = world.World; }, "a tick " + off + " ns away");
                    Assert.AreEqual(PhysStatus.InvalidArgument, refused.Status);
                    yield return new WaitForFixedUpdate();
                    Assert.Throws<PhysException>(
                        () => { PhysWorld made = world.World; }, "the second time, " + off + " ns away");
                }
                Object.Destroy(worldObject);
                yield return null;
                LogAssert.ignoreFailingMessages = false;
            }
        }
    }
}
