// A thin owner of one native world: it keeps the handle and one buffer, and calls Native.
// There is no physics, no mathematics and no conversion of axes in this package (docs/spec/FFI.md 9).
//
// PLAN RUN OF PHASE 5: STUBS. Every body throws.

using System;
using Unity.Collections;
using UnityEngine;

namespace PhysicsEngine
{
    /// <summary>A native call was refused. Only the editor and development builds throw it;
    /// a release build returns the status (docs/spec/FFI.md 3).</summary>
    public sealed class PhysException : Exception
    {
        public PhysStatus Status { get; }

        public PhysException(PhysStatus status, string message)
            : base(message)
        {
            Status = status;
        }
    }

    /// <summary>One simulated world. Not thread-safe by itself: a second call at the same time
    /// is refused with Busy.</summary>
    public sealed class PhysWorld : IDisposable
    {
        static Exception Stub(string name)
        {
            return new NotImplementedException("Phase 5 build run: PhysWorld." + name);
        }

        /// <summary>Makes the world. The package sets <c>structSize</c> and the convention.
        /// Throws in every build if the library refuses: there is no world to go on with.</summary>
        public PhysWorld(PhysWorldDesc desc)
        {
            throw Stub("PhysWorld");
        }

        /// <summary>The C handle: 0 after Dispose.</summary>
        public ulong Handle
        {
            get { throw Stub(nameof(Handle)); }
        }

        /// <summary>The tick after the last step.</summary>
        public ulong Tick
        {
            get { throw Stub(nameof(Tick)); }
        }

        public PhysStatus Step(out PhysStepReport report)
        {
            throw Stub(nameof(Step));
        }

        public PhysStatus CreateBody(PhysBodyDesc desc, out ulong body)
        {
            throw Stub(nameof(CreateBody));
        }

        public PhysStatus DestroyBody(ulong body)
        {
            throw Stub(nameof(DestroyBody));
        }

        public PhysStatus SetMass(ulong body, float kilograms)
        {
            throw Stub(nameof(SetMass));
        }

        /// <summary>Changes the velocities of a body at once by an impulse in kg m/s at a point of the
        /// world, as Rigidbody.AddForceAtPosition does with ForceMode.Impulse.</summary>
        public PhysStatus ApplyImpulse(ulong body, Vector3 impulse, Vector3 point)
        {
            throw Stub(nameof(ApplyImpulse));
        }

        public PhysStatus CreateShape(ulong body, PhysShapeDesc desc, out ulong shape)
        {
            throw Stub(nameof(CreateShape));
        }

        public PhysStatus DestroyShape(ulong shape)
        {
            throw Stub(nameof(DestroyShape));
        }

        /// <summary>The state of every body now, in a buffer of this object that the next call
        /// writes over. The buffer grows when there are more bodies than before; otherwise
        /// nothing is allocated.</summary>
        public NativeSlice<PhysBodyState> ReadStates()
        {
            throw Stub(nameof(ReadStates));
        }

        public ulong StateHash()
        {
            throw Stub(nameof(StateHash));
        }

        /// <summary>The last call on this world that failed, with the text of a panic.</summary>
        public PhysErrorDetail LastError(out string message)
        {
            throw Stub(nameof(LastError));
        }

        /// <summary>Frees the native world and the buffer. A second call does nothing.</summary>
        public void Dispose()
        {
            throw Stub(nameof(Dispose));
        }
    }
}
