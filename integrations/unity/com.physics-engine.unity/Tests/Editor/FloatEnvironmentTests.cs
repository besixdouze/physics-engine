// The Unity part of AT-05-03 (docs/spec/ACCEPTANCE.md section 3, Phase 5; docs/spec/DETERMINISM.md 2, row
// 12): on the threads Unity calls from, the float settings are the default ones, so the library's
// probe must not fire. docs/spec/FFI.md 15 names this as its first doubt. That the probe does fire
// when the settings are changed is the Rust test at_05_03_float_environment.

using System.Threading;
using NUnit.Framework;
using Unity.Collections;
using Unity.Jobs;

namespace PhysicsEngine.Tests
{
    public unsafe class FloatEnvironmentTests
    {
        const int Ticks = 10000;

        /// <summary>Steps a world of its own and returns the first status that is not Ok, and the hash.</summary>
        static (PhysStatus, ulong) Run()
        {
            var desc = new PhysWorldDesc
            {
                structSize = (uint)sizeof(PhysWorldDesc),
                convention = PhysConvention.Unity,
                tickNanos = 16666667,
                substeps = 4,
                maxBodies = 4,
                maxShapes = 4,
                maxAssets = 1,
                maxPairs = 16,
            };
            PhysStatus status = Native.phys_world_create(Native.AbiVersion, desc, out ulong world);
            if (status != PhysStatus.Ok)
            {
                return (status, 0);
            }
            var body = new PhysBodyDesc
            {
                structSize = (uint)sizeof(PhysBodyDesc),
                bodyType = PhysBodyType.Dynamic,
                rotation = UnityEngine.Quaternion.identity,
                angularVelocity = new UnityEngine.Vector3(0.1f, 3f, 0.2f),
                gravityScale = 1f,
                enabled = 1,
            };
            var shape = new PhysShapeDesc
            {
                structSize = (uint)sizeof(PhysShapeDesc),
                kind = PhysShapeKind.Box,
                size = new UnityEngine.Vector3(0.5f, 1f, 1.5f),
                localRotation = UnityEngine.Quaternion.identity,
                density = 1000f,
            };
            status = Native.phys_body_create(world, body, out ulong handle);
            if (status == PhysStatus.Ok)
            {
                status = Native.phys_shape_create(world, handle, shape, out _);
            }
            var report = new PhysStepReport { structSize = (uint)sizeof(PhysStepReport) };
            for (int tick = 0; tick < Ticks && status == PhysStatus.Ok; tick++)
            {
                status = Native.phys_world_step(world, ref report);
            }
            ulong hash = 0;
            if (status == PhysStatus.Ok)
            {
                status = Native.phys_world_state_hash(world, out hash);
            }
            Native.phys_world_destroy(world);
            return (status, hash);
        }

        struct StepJob : IJob
        {
            public NativeArray<ulong> result;

            public void Execute()
            {
                var (status, hash) = Run();
                result[0] = (ulong)status;
                result[1] = hash;
                result[2] = (ulong)Thread.CurrentThread.ManagedThreadId;
            }
        }

        // Catches: a probe that fires on Unity's own threads, so that the package is useless there; an editor
        // thread with other float settings, which would give a world another state than a server has.
        // Negative check (N-oracle): the three runs have one hash, so the same numbers were worked out on
        // each thread; that the probe can fire at all is the Rust test's to show.
        [Test]
        public void AT_05_03_TenThousandStepsOnEachKindOfUnityThread()
        {
            var (status, hash) = Run();
            Assert.AreEqual(PhysStatus.Ok, status, "Unity's main thread");
            Assert.AreNotEqual(0ul, hash);

            (PhysStatus status, ulong hash) managed = default;
            System.Exception thrown = null;
            var thread = new Thread(() =>
            {
                try
                {
                    managed = Run();
                }
                catch (System.Exception why)
                {
                    thrown = why;
                }
            });
            thread.Start();
            thread.Join();
            Assert.IsNull(thrown);
            Assert.AreEqual(PhysStatus.Ok, managed.status, "a managed thread");
            Assert.AreEqual(hash, managed.hash, "a managed thread");

            using (var result = new NativeArray<ulong>(3, Allocator.Persistent))
            {
                JobHandle job = new StepJob { result = result }.Schedule();
                JobHandle.ScheduleBatchedJobs();
                // Not Complete() at once: that could run the job on this thread.
                while (!job.IsCompleted)
                {
                    Thread.Sleep(1);
                }
                job.Complete();
                Assert.AreNotEqual(
                    (ulong)Thread.CurrentThread.ManagedThreadId, result[2], "the job ran on the main thread");
                Assert.AreEqual((ulong)PhysStatus.Ok, result[0], "a job worker thread");
                Assert.AreEqual(hash, result[1], "a job worker thread");
            }
        }
    }
}
