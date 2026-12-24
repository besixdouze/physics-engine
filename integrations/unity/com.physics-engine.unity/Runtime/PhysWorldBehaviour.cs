// The component that owns a native world, steps it once in every FixedUpdate and writes the poses
// the library reports to the Transforms of its bodies.
//
// The tick is set when the world is made and does not change afterwards: the engine has a fixed
// step only. Time.fixedDeltaTime is a float, and 1f / 60f gives 16666668 ns where a server written
// for 60 Hz has 16666667. Two peers with those two ticks drift apart, so a game with peers sets
// tickNanos itself.
//
// Nothing of the motion is worked out here: every number a Transform gets was copied out of the
// library in the same FixedUpdate (docs/phases/phase-05/PLAN.md section 9.1).

using System;
using System.Collections.Generic;
using Unity.Collections;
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

        /// <summary>How far tickNanos may be from Unity's own step, in nanoseconds: FixedUpdate runs
        /// at Unity's step, so a world with another tick would run at another speed than the game.</summary>
        const double AllowedTickDifference = 1000.0;

        // When the editor loads the scripts anew while the game plays, it keeps the private fields of a
        // component, but for those that say NonSerialized. The world does not live on, so what is said
        // about it must not either.
        [NonSerialized] PhysWorld world;
        [NonSerialized] PhysStatus status;
        [NonSerialized] bool destroyed;
        // Kept over such a reload, because Awake does not run again and OnDestroy still will.
        bool awoken;
        // Looked up by handle only. Its order is used once, in OnDestroy, where it changes nothing.
        readonly Dictionary<ulong, PhysBodyBehaviour> bodies = new Dictionary<ulong, PhysBodyBehaviour>();

        /// <summary>The native world, made in Awake, or on first use if that comes earlier, and
        /// freed in OnDestroy. Throws a PhysException each time while the world cannot be made, after
        /// OnDestroy, and on a component that was never active: Unity calls OnDestroy only on one
        /// whose Awake ran, so nobody would free the world.</summary>
        public PhysWorld World
        {
            get
            {
                if (world == null)
                {
                    // A world made in one of these cases would have nobody to free it. (`this == null`:
                    // Unity destroyed the component. Its name can no longer be asked for then.)
                    if (destroyed || this == null)
                    {
                        throw new PhysException(PhysStatus.InvalidHandle, "the world component was destroyed");
                    }
                    if (!awoken && !gameObject.activeInHierarchy)
                    {
                        throw new PhysException(
                            PhysStatus.InvalidHandle,
                            "the world component '" + name + "' was never active, so it has no world: activate "
                            + "its GameObject first");
                    }
                    world = Make();
                    status = PhysStatus.Ok;
                }
                return world;
            }
        }

        /// <summary>Ok, or what stopped this component: the status with which the world could not be
        /// made, or the one a call in FixedUpdate returned. After such a failure the component has
        /// logged one error and steps no more. InvalidHandle while there is no world for another
        /// reason: never active, destroyed, or switched off when the editor loaded the scripts
        /// anew.</summary>
        public PhysStatus Status
        {
            get { return status == PhysStatus.Ok && world == null ? PhysStatus.InvalidHandle : status; }
        }

        PhysWorld Make()
        {
            double unity = Math.Round((double)Time.fixedDeltaTime * 1e9);
            ulong tick = tickNanos != 0 ? tickNanos : (ulong)unity;
            double difference = (double)tick - unity;
            if (difference < -AllowedTickDifference || difference > AllowedTickDifference)
            {
                throw new PhysException(
                    PhysStatus.InvalidArgument,
                    "tickNanos is " + tick + " and Time.fixedDeltaTime is " + unity + " ns: more than "
                    + AllowedTickDifference + " ns apart");
            }
            return new PhysWorld(new PhysWorldDesc
            {
                tickNanos = tick,
                substeps = substeps,
                gravity = gravity,
                maxBodies = maxBodies,
                maxShapes = maxShapes,
                // Version 1.0 of the interface has no call that registers an asset.
                maxAssets = 0,
                maxPairs = maxPairs,
            });
        }

        void Fail(PhysStatus failed, string what)
        {
            status = failed;
            Debug.LogError("Physics Engine: " + what + ". The world of '" + name + "' steps no more.", this);
        }

        /// <summary>What the library recorded for the last call that failed, for the console.</summary>
        string Recorded()
        {
            try
            {
                PhysErrorDetail detail = world.LastError(out string message);
                return message.Length == 0
                    ? " (last error of the world: " + detail.status + ")"
                    : " (last error of the world: " + detail.status + ", \"" + message + "\")";
            }
            catch (PhysException)
            {
                return "";
            }
        }

        void Awake()
        {
            awoken = true;
            MakeIfThereIsNone();
        }

        // Awake has made the world, or has failed and said so. There is none and no failure only after
        // the editor loaded the scripts anew: then a component that is on is enabled again, without Awake.
        void OnEnable()
        {
            MakeIfThereIsNone();
        }

        void MakeIfThereIsNone()
        {
            if (world != null || status != PhysStatus.Ok)
            {
                return;
            }
            try
            {
                world = Make();
            }
            catch (PhysException refused)
            {
                Fail(refused.Status, "the world was not made: " + refused.Message);
            }
        }

        void FixedUpdate()
        {
            if (world == null || status != PhysStatus.Ok)
            {
                return;
            }
            PhysStatus stepped = world.Step(out _);
            if (stepped != PhysStatus.Ok)
            {
                Fail(stepped, "phys_world_step returned " + stepped + Recorded());
                return;
            }
            PhysStatus copied = world.CopyStates(out NativeSlice<PhysBodyState> states);
            if (copied != PhysStatus.Ok)
            {
                Fail(copied, "phys_bodies_copy_states returned " + copied + Recorded());
                return;
            }
            for (int k = 0; k < states.Length; k++)
            {
                PhysBodyState state = states[k];
                if (bodies.TryGetValue(state.body, out PhysBodyBehaviour body))
                {
                    body.Show(state);
                }
            }
        }

        void OnDestroy()
        {
            foreach (KeyValuePair<ulong, PhysBodyBehaviour> body in bodies)
            {
                body.Value.Forget();
            }
            bodies.Clear();
            destroyed = true;
            if (world != null)
            {
                world.Dispose();
                world = null;
            }
        }

        internal void Register(ulong handle, PhysBodyBehaviour body)
        {
            bodies[handle] = body;
        }

        internal void Unregister(ulong handle)
        {
            bodies.Remove(handle);
        }
    }
}
