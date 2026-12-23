// The 14 functions of the C interface, version 1.0 (docs/spec/FFI.md;
// docs/phases/phase-05/PLAN.md section 4): one DllImport for each, and nothing else.
//
// Every struct is blittable and goes behind a pointer, so no call allocates. `in`, `ref` and `out`
// are pointers to the caller's own variable. What comes back is the library's status, unchanged.
//
// The library never lets a panic out and takes any number as a handle (docs/spec/FFI.md 2 and 4),
// so a wrong call here is a status and not the end of the editor. A pointer is another matter:
// `phys_bodies_copy_states` writes `capacity` records of `stride` bytes to `states`, and the caller
// answers for that room.

using System.Runtime.InteropServices;
using UnityEngine;

namespace PhysicsEngine
{
    public static unsafe class Native
    {
        /// <summary>The library's file name without prefix and ending, as DllImport wants it.</summary>
        public const string Library = "phys_ffi";

        /// <summary>Major shifted by 16, then minor: the interface this package is written for.</summary>
        public const uint AbiVersion = 1u << 16;

        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern uint phys_abi_version();

        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_world_create(uint abiVersion, in PhysWorldDesc desc, out ulong world);

        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_world_destroy(ulong world);

        /// <summary>One fixed tick. The caller sets <c>report.structSize</c>.</summary>
        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_world_step(ulong world, ref PhysStepReport report);

        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_world_state_hash(ulong world, out ulong hash);

        /// <summary>The caller sets <c>detail.structSize</c>.</summary>
        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_world_last_error(ulong world, ref PhysErrorDetail detail);

        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_body_create(ulong world, in PhysBodyDesc desc, out ulong body);

        /// <summary>The shapes of the body go with it.</summary>
        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_body_destroy(ulong world, ulong body);

        /// <summary>Kilograms; 0: from the densities of the shapes.</summary>
        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_body_set_mass(ulong world, ulong body, float mass);

        /// <summary>An impulse in kg m/s at a point of the world: the velocities change at once.</summary>
        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_body_apply_impulse(
            ulong world, ulong body, in Vector3 impulse, in Vector3 point);

        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_shape_create(
            ulong world, ulong body, in PhysShapeDesc desc, out ulong shape);

        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_shape_destroy(ulong world, ulong shape);

        /// <summary>One record for every body, ascending slot. <c>stride</c> in bytes. With too little
        /// room: BufferTooSmall, nothing is written, and <c>count</c> is the number of bodies.</summary>
        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_bodies_copy_states(
            ulong world, PhysBodyState* states, uint capacity, uint stride, out uint count);

        /// <summary>Panics inside the library's guard and does nothing else: the world is poisoned and the
        /// call returns Panic. It is in every build of the library, so that the guard of the shipped
        /// file can be tried.</summary>
        [DllImport(Library, CallingConvention = CallingConvention.Cdecl)]
        public static extern PhysStatus phys_debug_force_panic(ulong world);
    }
}
