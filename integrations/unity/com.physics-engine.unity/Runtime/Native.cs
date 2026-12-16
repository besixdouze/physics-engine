// The 14 functions of the C interface, version 1.0 (docs/spec/FFI.md;
// docs/phases/phase-05/PLAN.md section 4).
//
// PLAN RUN OF PHASE 5: STUBS. Every body throws. The build run puts
//     [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
//     public static extern ...
// in the place of each body and keeps the signature. They are not DllImport already because the
// library is a stub too: its panics would leave it and end the editor.
//
// Every struct is blittable and goes behind a pointer, so no call allocates.

using System;
using UnityEngine;

namespace PhysicsEngine
{
    public static unsafe class Native
    {
        /// <summary>The library's file name without prefix and ending, as DllImport wants it.</summary>
        public const string Library = "phys_ffi";

        /// <summary>Major shifted by 16, then minor: the interface this package is written for.</summary>
        public const uint AbiVersion = 1u << 16;

        static Exception Stub(string name)
        {
            return new NotImplementedException("Phase 5 build run: " + name);
        }

        public static uint phys_abi_version()
        {
            throw Stub(nameof(phys_abi_version));
        }

        public static PhysStatus phys_world_create(uint abiVersion, in PhysWorldDesc desc, out ulong world)
        {
            throw Stub(nameof(phys_world_create));
        }

        public static PhysStatus phys_world_destroy(ulong world)
        {
            throw Stub(nameof(phys_world_destroy));
        }

        /// <summary>One fixed tick. The caller sets <c>report.structSize</c>.</summary>
        public static PhysStatus phys_world_step(ulong world, ref PhysStepReport report)
        {
            throw Stub(nameof(phys_world_step));
        }

        public static PhysStatus phys_world_state_hash(ulong world, out ulong hash)
        {
            throw Stub(nameof(phys_world_state_hash));
        }

        /// <summary>The caller sets <c>detail.structSize</c>.</summary>
        public static PhysStatus phys_world_last_error(ulong world, ref PhysErrorDetail detail)
        {
            throw Stub(nameof(phys_world_last_error));
        }

        public static PhysStatus phys_body_create(ulong world, in PhysBodyDesc desc, out ulong body)
        {
            throw Stub(nameof(phys_body_create));
        }

        public static PhysStatus phys_body_destroy(ulong world, ulong body)
        {
            throw Stub(nameof(phys_body_destroy));
        }

        /// <summary>Kilograms; 0: from the densities of the shapes.</summary>
        public static PhysStatus phys_body_set_mass(ulong world, ulong body, float mass)
        {
            throw Stub(nameof(phys_body_set_mass));
        }

        /// <summary>An impulse in kg m/s at a point of the world: the velocities change at once.</summary>
        public static PhysStatus phys_body_apply_impulse(ulong world, ulong body, in Vector3 impulse, in Vector3 point)
        {
            throw Stub(nameof(phys_body_apply_impulse));
        }

        public static PhysStatus phys_shape_create(ulong world, ulong body, in PhysShapeDesc desc, out ulong shape)
        {
            throw Stub(nameof(phys_shape_create));
        }

        public static PhysStatus phys_shape_destroy(ulong world, ulong shape)
        {
            throw Stub(nameof(phys_shape_destroy));
        }

        /// <summary>One record for every body, ascending slot. <c>stride</c> in bytes.</summary>
        public static PhysStatus phys_bodies_copy_states(
            ulong world, PhysBodyState* states, uint capacity, uint stride, out uint count)
        {
            throw Stub(nameof(phys_bodies_copy_states));
        }

        /// <summary>Panics inside the library's guard and does nothing else. For tests.</summary>
        public static PhysStatus phys_debug_force_panic(ulong world)
        {
            throw Stub(nameof(phys_debug_force_panic));
        }
    }
}
