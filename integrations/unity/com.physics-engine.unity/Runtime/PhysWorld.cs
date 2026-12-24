// A thin owner of one native world: it keeps the handle and one buffer, and calls Native.
// There is no physics, no mathematics and no conversion of axes in this package (docs/spec/FFI.md 9).
//
// What a refused call does is the same in every build, in the editor as in a player:
// - a method that returns a PhysStatus returns the library's status and does not throw;
// - a method with nothing to return a status in (the constructor, StateHash, ReadStates, LastError)
//   throws a PhysException that carries it.
// docs/spec/FFI.md 3 proposed exceptions in the editor and in development builds only. That needs
// code that asks which build it is in, and every test of this package runs in the editor: the path
// of a release build would be one that no test has run (docs/DECISIONS.md, the choices of the
// Phase 5 build run).

using System;
using System.Collections.Generic;
using System.Runtime.CompilerServices;
using System.Text;
using Unity.Collections;
using Unity.Collections.LowLevel.Unsafe;
using UnityEngine;

// For PhysWorld.Living only.
[assembly: InternalsVisibleTo("PhysicsEngine.Editor")]

namespace PhysicsEngine
{
    /// <summary>A native call was refused where there was no status to return. Thrown in every
    /// build.</summary>
    public sealed class PhysException : Exception
    {
        public PhysStatus Status { get; }

        public PhysException(PhysStatus status, string message)
            : base(message)
        {
            Status = status;
        }
    }

    /// <summary>One simulated world. Dispose it: the library has 64 places for worlds, and one that
    /// is not disposed keeps its place until the process ends. Not thread-safe by itself: the
    /// library refuses a second call at the same time with Busy, and the buffer of ReadStates is one.</summary>
    public sealed unsafe class PhysWorld : IDisposable
    {
        const int FirstRoom = 16;

        // Every world that was made and not disposed, so that all of them can be freed when the C# side
        // ends before the process does: the editor does that when it loads the scripts anew
        // (Editor/FreeWorldsOnReload.cs). Kept in every build, and used by nothing else. Worlds can be
        // made on any thread, so the list is its own lock.
        static readonly List<PhysWorld> living = new List<PhysWorld>();

        ulong handle;
        ulong tick;
        NativeArray<PhysBodyState> states;
        int room;

        /// <summary>Makes the world. The package sets <c>structSize</c> and the convention.
        /// Throws in every build if the library refuses: there is no world to go on with.</summary>
        public PhysWorld(PhysWorldDesc desc)
        {
            desc.structSize = (uint)sizeof(PhysWorldDesc);
            desc.convention = PhysConvention.Unity;
            PhysStatus status = Native.phys_world_create(Native.AbiVersion, desc, out ulong made);
            if (status != PhysStatus.Ok)
            {
                throw new PhysException(status, "phys_world_create returned " + status);
            }
            handle = made;
            lock (living)
            {
                living.Add(this);
            }
        }

        /// <summary>The worlds that were made and not disposed, at this moment.</summary>
        internal static PhysWorld[] Living()
        {
            lock (living)
            {
                return living.ToArray();
            }
        }

        /// <summary>The C handle: 0 after Dispose.</summary>
        public ulong Handle
        {
            get { return handle; }
        }

        /// <summary>The tick after the last step that this object made: 0 before the first.</summary>
        public ulong Tick
        {
            get { return tick; }
        }

        public PhysStatus Step(out PhysStepReport report)
        {
            report = new PhysStepReport { structSize = (uint)sizeof(PhysStepReport) };
            PhysStatus status = Native.phys_world_step(handle, ref report);
            if (status == PhysStatus.Ok)
            {
                tick = report.tick;
            }
            return status;
        }

        /// <summary>The package sets <c>structSize</c>. <c>body</c> is 0 if the call is refused.</summary>
        public PhysStatus CreateBody(PhysBodyDesc desc, out ulong body)
        {
            desc.structSize = (uint)sizeof(PhysBodyDesc);
            // A refused call writes nothing, and `out` hands the library the caller's own variable.
            body = 0;
            return Native.phys_body_create(handle, desc, out body);
        }

        /// <summary>The shapes of the body go with it.</summary>
        public PhysStatus DestroyBody(ulong body)
        {
            return Native.phys_body_destroy(handle, body);
        }

        /// <summary>Kilograms; 0: from the densities of the shapes. A negative mass is refused.</summary>
        public PhysStatus SetMass(ulong body, float kilograms)
        {
            return Native.phys_body_set_mass(handle, body, kilograms);
        }

        /// <summary>Changes the velocities of a body at once by an impulse in kg m/s at a point of the
        /// world, as Rigidbody.AddForceAtPosition does with ForceMode.Impulse.</summary>
        public PhysStatus ApplyImpulse(ulong body, Vector3 impulse, Vector3 point)
        {
            return Native.phys_body_apply_impulse(handle, body, impulse, point);
        }

        /// <summary>The package sets <c>structSize</c>. <c>shape</c> is 0 if the call is refused.</summary>
        public PhysStatus CreateShape(ulong body, PhysShapeDesc desc, out ulong shape)
        {
            desc.structSize = (uint)sizeof(PhysShapeDesc);
            shape = 0;
            return Native.phys_shape_create(handle, body, desc, out shape);
        }

        public PhysStatus DestroyShape(ulong shape)
        {
            return Native.phys_shape_destroy(handle, shape);
        }

        /// <summary>The state of every body now, in a buffer of this object that the next call
        /// writes over. The buffer grows when there are more bodies than before; otherwise
        /// nothing is allocated.</summary>
        public NativeSlice<PhysBodyState> ReadStates()
        {
            PhysStatus status = CopyStates(out NativeSlice<PhysBodyState> copied);
            if (status != PhysStatus.Ok)
            {
                throw new PhysException(status, "phys_bodies_copy_states returned " + status);
            }
            return copied;
        }

        /// <summary>ReadStates with its status returned, for a caller that runs every tick.</summary>
        internal PhysStatus CopyStates(out NativeSlice<PhysBodyState> copied)
        {
            copied = default;
            while (true)
            {
                // With no room the library does not look at the pointer.
                PhysBodyState* to = room > 0 ? (PhysBodyState*)states.GetUnsafePtr() : null;
                PhysStatus status = Native.phys_bodies_copy_states(
                    handle, to, (uint)room, (uint)sizeof(PhysBodyState), out uint count);
                if (status == PhysStatus.BufferTooSmall && count > (uint)room)
                {
                    Grow((int)count);
                    continue;
                }
                if (status == PhysStatus.Ok && count > 0)
                {
                    copied = new NativeSlice<PhysBodyState>(states, 0, (int)count);
                }
                return status;
            }
        }

        void Grow(int needed)
        {
            int wanted = Math.Max(needed, Math.Max(FirstRoom, 2 * room));
            if (states.IsCreated)
            {
                states.Dispose();
            }
            states = new NativeArray<PhysBodyState>(
                wanted, Allocator.Persistent, NativeArrayOptions.UninitializedMemory);
            room = wanted;
        }

        public ulong StateHash()
        {
            PhysStatus status = Native.phys_world_state_hash(handle, out ulong hash);
            if (status != PhysStatus.Ok)
            {
                throw new PhysException(status, "phys_world_state_hash returned " + status);
            }
            return hash;
        }

        /// <summary>The last call on this world that failed, with the text of a panic. The library
        /// keeps it until another call fails; a call that succeeds does not clear it.</summary>
        public PhysErrorDetail LastError(out string message)
        {
            var detail = new PhysErrorDetail { structSize = (uint)sizeof(PhysErrorDetail) };
            PhysStatus status = Native.phys_world_last_error(handle, ref detail);
            if (status != PhysStatus.Ok)
            {
                throw new PhysException(status, "phys_world_last_error returned " + status);
            }
            // UTF-8, ended with a zero; the library never fills the last byte with anything else.
            const int size = 224;
            int length = 0;
            while (length < size && detail.message[length] != 0)
            {
                length++;
            }
            message = length == 0 ? "" : Encoding.UTF8.GetString(detail.message, length);
            return detail;
        }

        /// <summary>Frees the native world and the buffer. A second call does nothing. If another
        /// thread is in a call on this world, the library refuses (Busy): the world lives on, this
        /// throws, and Dispose can be called again.</summary>
        public void Dispose()
        {
            if (handle != 0)
            {
                PhysStatus status = Native.phys_world_destroy(handle);
                // InvalidHandle: someone destroyed it through Native. It is gone all the same.
                if (status != PhysStatus.Ok && status != PhysStatus.InvalidHandle)
                {
                    throw new PhysException(status, "phys_world_destroy returned " + status);
                }
                handle = 0;
                lock (living)
                {
                    living.Remove(this);
                }
            }
            if (states.IsCreated)
            {
                states.Dispose();
            }
            room = 0;
        }
    }
}
