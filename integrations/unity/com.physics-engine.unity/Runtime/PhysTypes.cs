// The plain data that crosses to the native library (docs/spec/FFI.md;
// docs/phases/phase-05/PLAN.md section 4). Every struct has the byte layout of its namesake in
// crates/phys_ffi/src/types.rs. The test LayoutTests holds the offsets with a table of its own.
//
// All numbers are in Unity's axes (left-handed, Y up, Z forward), metres, kilograms, seconds and
// radians. The library converts them (PhysConvention.Unity); nothing is converted here.

using System.Runtime.InteropServices;
using UnityEngine;

namespace PhysicsEngine
{
    /// <summary>What every call returns: the numbers of docs/spec/ARCHITECTURE.md section 7.</summary>
    public enum PhysStatus : uint
    {
        Ok = 0,
        InvalidHandle = 1,
        InvalidArgument = 2,
        CapacityExceeded = 3,
        WorldPoisoned = 4,
        Busy = 5,
        BufferTooSmall = 6,
        BadImage = 7,
        VersionMismatch = 8,
        AssetMissing = 9,
        AssetMismatch = 10,
        NonFinite = 11,
        Panic = 12,
        FpEnvironment = 13,
        Unsupported = 14,
        OutOfMemory = 15,
    }

    /// <summary>The axes a world's numbers are in, chosen once when it is made.</summary>
    public enum PhysConvention : uint
    {
        Engine = 0,
        Unity = 1,
    }

    public enum PhysBodyType : uint
    {
        Static = 0,
        Kinematic = 1,
        Dynamic = 2,
    }

    public enum PhysShapeKind : uint
    {
        Sphere = 0,
        Box = 1,
        Capsule = 2,
    }

    /// <summary>48 bytes. <c>structSize</c> is the size this code was compiled with.</summary>
    [StructLayout(LayoutKind.Sequential)]
    public struct PhysWorldDesc
    {
        public uint structSize;
        public PhysConvention convention;
        public ulong tickNanos;
        public uint substeps;
        public Vector3 gravity;
        public uint maxBodies;
        public uint maxShapes;
        public uint maxAssets;
        public uint maxPairs;
    }

    /// <summary>88 bytes.</summary>
    [StructLayout(LayoutKind.Sequential)]
    public struct PhysBodyDesc
    {
        public uint structSize;
        public PhysBodyType bodyType;
        public ulong userTag;
        public Vector3 position;
        public Quaternion rotation;
        /// <summary>Of the centre of mass.</summary>
        public Vector3 linearVelocity;
        /// <summary>Radians per second.</summary>
        public Vector3 angularVelocity;
        public float gravityScale;
        public float linearDamping;
        public float angularDamping;
        /// <summary>Kilograms. 0: the mass comes from the densities of the shapes.</summary>
        public float mass;
        /// <summary>0 or 1.</summary>
        public uint enabled;
    }

    /// <summary>64 bytes.</summary>
    [StructLayout(LayoutKind.Sequential)]
    public struct PhysShapeDesc
    {
        public uint structSize;
        public PhysShapeKind kind;
        /// <summary>Sphere (radius, 0, 0); box: half extents; capsule (half height, radius, 0)
        /// along Y. A number the kind does not use is 0.</summary>
        public Vector3 size;
        public Vector3 localPosition;
        public Quaternion localRotation;
        public float density;
        public float staticFriction;
        public float kineticFriction;
        public float restitution;
    }

    /// <summary>64 bytes: one body as the library reports it.</summary>
    [StructLayout(LayoutKind.Sequential)]
    public struct PhysBodyState
    {
        public ulong body;
        /// <summary>The body's origin: what a Transform holds.</summary>
        public Vector3 position;
        public Quaternion rotation;
        /// <summary>Of the centre of mass.</summary>
        public Vector3 linearVelocity;
        public Vector3 angularVelocity;
        /// <summary>Bits 0 and 1: the type; bit 2: enabled; bit 3: asleep.</summary>
        public uint flags;
    }

    /// <summary>32 bytes.</summary>
    [StructLayout(LayoutKind.Sequential)]
    public struct PhysStepReport
    {
        public uint structSize;
        public uint awakeBodies;
        public uint retiredSlots;
        public uint pairs;
        public uint outOfRangeBodies;
        public uint reserved;
        /// <summary>The world's tick after the step.</summary>
        public ulong tick;
    }

    /// <summary>256 bytes: the last call on a world that failed.</summary>
    [StructLayout(LayoutKind.Sequential)]
    public unsafe struct PhysErrorDetail
    {
        public uint structSize;
        public PhysStatus status;
        /// <summary>For CapacityExceeded: 1 bodies, 2 shapes, 3 assets, 4 pairs.</summary>
        public uint capacityKind;
        public uint reserved;
        public ulong needed;
        public ulong offset;
        /// <summary>For Panic: UTF-8, ended with a zero.</summary>
        public fixed byte message[224];
    }
}
