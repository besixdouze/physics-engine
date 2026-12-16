// The Unity part of AT-05-02 (gate item G5.2): a forced panic and bad handles return errors and the
// editor goes on (docs/spec/ACCEPTANCE.md section 3, Phase 5; docs/spec/FFI.md 4). The same checks and
// more run without Unity in acceptance/tests/p05_errors.rs; here the caller is Mono in the editor.
//
// "The editor is still running" is shown by the run itself: a process that ended writes no results
// file, and integrations/unity/run_tests.py then fails.

using System.Collections.Generic;
using NUnit.Framework;

namespace PhysicsEngine.Tests
{
    public unsafe class PanicAndHandleTests
    {
        const int RandomHandles = 10000;

        static ulong World()
        {
            var desc = new PhysWorldDesc
            {
                structSize = (uint)sizeof(PhysWorldDesc),
                convention = PhysConvention.Unity,
                tickNanos = 16666667,
                substeps = 4,
                maxBodies = 16,
                maxShapes = 16,
                maxAssets = 1,
                maxPairs = 64,
            };
            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_create(Native.AbiVersion, desc, out ulong world));
            Assert.AreNotEqual(0ul, world);
            return world;
        }

        static PhysBodyDesc BodyDesc()
        {
            return new PhysBodyDesc
            {
                structSize = (uint)sizeof(PhysBodyDesc),
                bodyType = PhysBodyType.Dynamic,
                rotation = UnityEngine.Quaternion.identity,
                angularVelocity = new UnityEngine.Vector3(1f, 2f, 3f),
                gravityScale = 1f,
                mass = 1f,
                enabled = 1,
            };
        }

        static PhysShapeDesc ShapeDesc()
        {
            return new PhysShapeDesc
            {
                structSize = (uint)sizeof(PhysShapeDesc),
                kind = PhysShapeKind.Box,
                size = new UnityEngine.Vector3(0.5f, 1f, 1.5f),
                localRotation = UnityEngine.Quaternion.identity,
                density = 1000f,
                staticFriction = 0.5f,
                kineticFriction = 0.5f,
            };
        }

        static (ulong body, ulong shape) Body(ulong world)
        {
            Assert.AreEqual(PhysStatus.Ok, Native.phys_body_create(world, BodyDesc(), out ulong body));
            Assert.AreEqual(PhysStatus.Ok, Native.phys_shape_create(world, body, ShapeDesc(), out ulong shape));
            return (body, shape);
        }

        static ulong Hash(ulong world)
        {
            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_state_hash(world, out ulong hash));
            return hash;
        }

        static PhysStatus Step(ulong world)
        {
            var report = new PhysStepReport { structSize = (uint)sizeof(PhysStepReport) };
            return Native.phys_world_step(world, ref report);
        }

        static PhysStatus Push(ulong world, ulong body)
        {
            return Native.phys_body_apply_impulse(
                world, body, new UnityEngine.Vector3(1f, 2f, 3f), new UnityEngine.Vector3(0.5f, 0f, 0f));
        }

        static PhysErrorDetail LastError(ulong world)
        {
            var detail = new PhysErrorDetail { structSize = (uint)sizeof(PhysErrorDetail) };
            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_last_error(world, ref detail));
            return detail;
        }

        static PhysStatus Copy(ulong world, out uint count)
        {
            var states = stackalloc PhysBodyState[16];
            return Native.phys_bodies_copy_states(world, states, 16, (uint)sizeof(PhysBodyState), out count);
        }

        /// <summary>Every call with a world in its first place, that world being none.</summary>
        static void AllRefuseTheWorld(ulong world, ulong body, ulong shape, string what)
        {
            string at = what + ", 0x" + world.ToString("x16");
            var detail = new PhysErrorDetail { structSize = (uint)sizeof(PhysErrorDetail) };
            Assert.AreEqual(PhysStatus.InvalidHandle, Step(world), at);
            Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_world_state_hash(world, out _), at);
            Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_world_last_error(world, ref detail), at);
            Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_body_create(world, BodyDesc(), out _), at);
            Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_body_set_mass(world, body, 1f), at);
            Assert.AreEqual(PhysStatus.InvalidHandle, Push(world, body), at);
            Assert.AreEqual(
                PhysStatus.InvalidHandle, Native.phys_shape_create(world, body, ShapeDesc(), out _), at);
            Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_shape_destroy(world, shape), at);
            Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_body_destroy(world, body), at);
            Assert.AreEqual(PhysStatus.InvalidHandle, Copy(world, out _), at);
            Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_debug_force_panic(world), at);
            Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_world_destroy(world), at);
        }

        /// <summary>Every call with a body or a shape, that one being none.</summary>
        static void AllRefuseTheThing(ulong world, ulong bad, string what)
        {
            string at = what + ", 0x" + bad.ToString("x16");
            Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_body_set_mass(world, bad, 1f), at);
            Assert.AreEqual(PhysStatus.InvalidHandle, Push(world, bad), at);
            Assert.AreEqual(
                PhysStatus.InvalidHandle, Native.phys_shape_create(world, bad, ShapeDesc(), out _), at);
        }

        // Catches: a panic that crosses the C boundary: Mono cannot catch it and the editor closes; a caught
        // panic after which the world steps on as if nothing had happened; a panic that spoils another
        // world; a message that is lost.
        // Negative check (N-mutation, in the build run and at the gate): a library without the guard ends
        // the editor, there is no results file, and run_tests.py fails. N-oracle, here: the twin of the
        // other world, which never met the panic, has the same hash after every tick.
        [Test]
        public void AT_05_02_AForcedPanicIsAnErrorAndTheEditorGoesOn()
        {
            ulong hit = World(), other = World(), twin = World();
            var (body, shape) = Body(hit);
            Body(other);
            Body(twin);
            Assert.AreEqual(PhysStatus.Ok, Step(hit));
            Assert.AreEqual(Hash(twin), Hash(other));

            Assert.AreEqual(PhysStatus.Panic, Native.phys_debug_force_panic(hit));

            Assert.AreEqual(PhysStatus.WorldPoisoned, Step(hit));
            Assert.AreEqual(PhysStatus.WorldPoisoned, Native.phys_world_state_hash(hit, out _));
            Assert.AreEqual(PhysStatus.WorldPoisoned, Native.phys_body_create(hit, BodyDesc(), out _));
            Assert.AreEqual(PhysStatus.WorldPoisoned, Native.phys_body_set_mass(hit, body, 2f));
            Assert.AreEqual(PhysStatus.WorldPoisoned, Push(hit, body));
            Assert.AreEqual(PhysStatus.WorldPoisoned, Native.phys_shape_create(hit, body, ShapeDesc(), out _));
            Assert.AreEqual(PhysStatus.WorldPoisoned, Native.phys_shape_destroy(hit, shape));
            Assert.AreEqual(PhysStatus.WorldPoisoned, Native.phys_body_destroy(hit, body));
            Assert.AreEqual(PhysStatus.WorldPoisoned, Native.phys_debug_force_panic(hit));
            Assert.AreEqual(PhysStatus.Ok, Copy(hit, out uint count));
            Assert.AreEqual(1u, count);
            PhysErrorDetail detail = LastError(hit);
            Assert.AreEqual(PhysStatus.Panic, detail.status);
            Assert.AreNotEqual(0, detail.message[0], "the panic's message is empty");

            Assert.AreEqual(PhysStatus.Ok, LastError(other).status);
            for (int tick = 0; tick < 60; tick++)
            {
                Assert.AreEqual(PhysStatus.Ok, Step(other));
                Assert.AreEqual(PhysStatus.Ok, Step(twin));
                Assert.AreEqual(Hash(twin), Hash(other), "tick " + tick);
            }

            foreach (ulong world in new[] { hit, other, twin })
            {
                Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(world));
                Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_world_destroy(world));
            }
            ulong next = World();
            Assert.AreEqual(PhysStatus.Ok, Step(next));
            Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(next));
        }

        // Catches: a body of a destroyed world that the next world in its place takes for its own (finding M3 of
        // the Phase 5 test review); a world that starts too close after the last one, so that a slot used a few
        // times gets a number of that one. With every other place taken, the next world gets that very place.
        // Negative check (N-oracle): the new world's own body and shape are taken.
        [Test]
        public void AT_05_02_HandlesOfADestroyedWorldAreRefusedInItsPlace()
        {
            var others = new List<ulong>();
            for (int k = 0; k < 63; k++)
            {
                others.Add(World());
            }
            var old = new List<(ulong world, ulong body, ulong shape)>();
            for (int round = 0; round < 20; round++)
            {
                ulong world = World();
                var (body, shape) = Body(world);
                var mine = new List<(ulong world, ulong body, ulong shape)> { (world, body, shape) };
                // The same slots again, four times, three, two, one and not at all: a world that starts only a
                // little after the one before it then gives out the same number in the next round.
                for (int again = 4 - round % 5; again > 0; again--)
                {
                    Assert.AreEqual(PhysStatus.Ok, Native.phys_shape_destroy(world, shape), "N-oracle");
                    Assert.AreEqual(PhysStatus.Ok, Native.phys_body_destroy(world, body), "N-oracle");
                    (body, shape) = Body(world);
                    mine.Add((world, body, shape));
                }
                ulong before = Hash(world);
                foreach (var gone in old)
                {
                    string what = "of a world destroyed before round " + round;
                    AllRefuseTheWorld(gone.world, body, shape, "a world " + what);
                    AllRefuseTheThing(world, gone.body, "a body " + what);
                    Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_body_destroy(world, gone.body), what);
                    Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_shape_destroy(world, gone.shape), what);
                }
                Assert.AreEqual(before, Hash(world), "a refused call changed the world");
                Assert.AreEqual(PhysStatus.Ok, Native.phys_shape_destroy(world, shape), "N-oracle");
                Assert.AreEqual(PhysStatus.Ok, Native.phys_body_destroy(world, body), "N-oracle");
                Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(world));
                old.AddRange(mine);
            }
            foreach (ulong world in others)
            {
                Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(world));
            }
        }

        // Catches: an index used without a check; a generation that is not compared; a handle that says
        // neither which kind of thing nor which world it names; a pointer given out as a handle, so that a
        // random number crashes the editor; a refused call that changes a world.
        // Negative check (N-oracle): the good handles are taken.
        [Test]
        public void AT_05_02_BadHandlesAreRefused()
        {
            foreach (int seed in new[] { 1, 2, 3 })
            {
                var random = new System.Random(seed);
                ulong gone = World();
                var (goneBody, goneShape) = Body(gone);
                Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(gone));

                ulong world = World(), other = World();
                var (body, shape) = Body(world);
                var (otherBody, otherShape) = Body(other);
                var (deadBody, deadShape) = Body(world);
                Assert.AreEqual(PhysStatus.Ok, Native.phys_body_destroy(world, deadBody));
                var (again, againShape) = Body(world);
                Assert.AreNotEqual(deadBody, again, "a slot lives again under the same handle");
                Assert.AreNotEqual(deadShape, againShape, "a slot lives again under the same handle");
                var living = new HashSet<ulong>
                {
                    world, other, body, shape, otherBody, otherShape, again, againShape,
                };
                ulong before = Hash(world), otherBefore = Hash(other);

                foreach (ulong bad in new[] { 0ul, gone, body, shape, otherBody })
                {
                    AllRefuseTheWorld(bad, body, shape, "not a world");
                }
                foreach (ulong bad in new[] { 0ul, world, other, shape, deadBody, deadShape, otherBody, goneBody })
                {
                    AllRefuseTheThing(world, bad, "not a body of this world");
                    Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_body_destroy(world, bad));
                }
                foreach (ulong bad in new[] { 0ul, world, body, deadShape, deadBody, otherShape, goneShape })
                {
                    Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_shape_destroy(world, bad));
                }
                for (int k = 0; k < RandomHandles; k++)
                {
                    // Any number at all, or one that looks like a handle: a small generation and index.
                    ulong bad = ((ulong)(uint)random.Next(int.MinValue, int.MaxValue) << 32)
                        | (uint)random.Next(int.MinValue, int.MaxValue);
                    if (k % 2 == 1)
                    {
                        bad = ((ulong)random.Next(0, 4) << 32) | ((ulong)random.Next(0, 256) << 24)
                            | (ulong)random.Next(0, 20);
                    }
                    if (living.Contains(bad))
                    {
                        continue;
                    }
                    AllRefuseTheWorld(bad, body, shape, "a random number");
                    AllRefuseTheThing(world, bad, "a random number");
                    Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_body_destroy(world, bad));
                    Assert.AreEqual(PhysStatus.InvalidHandle, Native.phys_shape_destroy(world, bad));
                }
                Assert.AreEqual(before, Hash(world), "a refused call changed the world");
                Assert.AreEqual(otherBefore, Hash(other), "a refused call changed the other world");

                Assert.AreEqual(PhysStatus.Ok, Push(world, body), "N-oracle");
                Assert.AreEqual(PhysStatus.Ok, Native.phys_body_set_mass(world, body, 2f), "N-oracle");
                Assert.AreEqual(PhysStatus.Ok, Native.phys_shape_destroy(world, shape), "N-oracle");
                Assert.AreEqual(PhysStatus.Ok, Native.phys_body_destroy(world, body), "N-oracle");
                Assert.AreNotEqual(before, Hash(world), "N-oracle");
                Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(world));
                Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(other));
            }
        }
    }
}
