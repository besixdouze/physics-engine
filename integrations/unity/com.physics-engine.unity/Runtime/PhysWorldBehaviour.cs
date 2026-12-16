// The component that owns a native world, steps it once in every FixedUpdate and writes the poses
// the library reports to the Transforms of its bodies.
//
// The tick is set when the world is made and does not change afterwards: the engine has a fixed
// step only. Time.fixedDeltaTime is a float, and 1f / 60f gives 16666668 ns where a server written
// for 60 Hz has 16666667. Two peers with those two ticks drift apart, so a game with peers sets
// tickNanos itself.
//
// PLAN RUN OF PHASE 5: STUBS. Every body throws.

using System;
using UnityEngine;

namespace PhysicsEngine
{
    [DefaultExecutionOrder(-100)]
    [AddComponentMenu("Physics Engine/World")]
    public sealed class PhysWorldBehaviour : MonoBehaviour
    {
        public Vector3 gravity = new Vector3(0f, -9.81f, 0f);

        [Tooltip("The tick in nanoseconds, the same on every peer. 0: Time.fixedDeltaTime to the nearest "
            + "nanosecond. More than 1000 away from Time.fixedDeltaTime: the world is not made.")]
        public ulong tickNanos;

        [Tooltip("Parts into which the library divides a tick.")]
        public uint substeps = 4;

        public uint maxBodies = 1024;
        public uint maxShapes = 4096;
        public uint maxPairs = 65536;

        static Exception Stub(string name)
        {
            return new NotImplementedException("Phase 5 build run: PhysWorldBehaviour." + name);
        }

        /// <summary>The native world, made on first use and freed in OnDestroy.</summary>
        public PhysWorld World
        {
            get { throw Stub(nameof(World)); }
        }

        /// <summary>What the last call that failed in FixedUpdate returned, or Ok. After such a
        /// failure the component logs one error and steps no more.</summary>
        public PhysStatus Status
        {
            get { throw Stub(nameof(Status)); }
        }

        void Awake()
        {
            throw Stub(nameof(Awake));
        }

        void FixedUpdate()
        {
            throw Stub(nameof(FixedUpdate));
        }

        void OnDestroy()
        {
        }
    }
}
