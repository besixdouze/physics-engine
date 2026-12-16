// The Unity part of AT-05-02 (gate item G5.2): the C# side and the library agree on the version and
// on every byte that crosses (docs/spec/ACCEPTANCE.md section 3, Phase 5;
// docs/phases/phase-05/PLAN.md section 4). The tables are the test's own, written from PLAN.md. The
// Rust test at_05_02_bad_arguments holds the library's structs to the same numbers.

using System;
using System.Runtime.InteropServices;
using NUnit.Framework;
using Unity.Collections.LowLevel.Unsafe;

namespace PhysicsEngine.Tests
{
    public class LayoutTests
    {
        static string FirstDifference(Type type, int size, (string name, int offset)[] fields)
        {
            if (Marshal.SizeOf(type) != size)
            {
                return type.Name + " has " + Marshal.SizeOf(type) + " bytes, PLAN.md says " + size;
            }
            if (type.GetFields().Length != fields.Length)
            {
                return type.Name + " has " + type.GetFields().Length + " fields, PLAN.md has " + fields.Length;
            }
            foreach (var (name, offset) in fields)
            {
                int at = (int)Marshal.OffsetOf(type, name);
                if (at != offset)
                {
                    return type.Name + "." + name + " is at " + at + ", PLAN.md says " + offset;
                }
            }
            return null;
        }

        static readonly (string, int)[] WorldDesc =
        {
            ("structSize", 0), ("convention", 4), ("tickNanos", 8), ("substeps", 16), ("gravity", 20),
            ("maxBodies", 32), ("maxShapes", 36), ("maxAssets", 40), ("maxPairs", 44),
        };

        static readonly (string, int)[] BodyDesc =
        {
            ("structSize", 0), ("bodyType", 4), ("userTag", 8), ("position", 16), ("rotation", 28),
            ("linearVelocity", 44), ("angularVelocity", 56), ("gravityScale", 68), ("linearDamping", 72),
            ("angularDamping", 76), ("mass", 80), ("enabled", 84),
        };

        static readonly (string, int)[] ShapeDesc =
        {
            ("structSize", 0), ("kind", 4), ("size", 8), ("localPosition", 20), ("localRotation", 32),
            ("density", 48), ("staticFriction", 52), ("kineticFriction", 56), ("restitution", 60),
        };

        static readonly (string, int)[] BodyState =
        {
            ("body", 0), ("position", 8), ("rotation", 20), ("linearVelocity", 36), ("angularVelocity", 48),
            ("flags", 60),
        };

        static readonly (string, int)[] StepReport =
        {
            ("structSize", 0), ("awakeBodies", 4), ("retiredSlots", 8), ("pairs", 12), ("outOfRangeBodies", 16),
            ("reserved", 20), ("tick", 24),
        };

        static readonly (string, int)[] ErrorDetail =
        {
            ("structSize", 0), ("status", 4), ("capacityKind", 8), ("reserved", 12), ("needed", 16),
            ("offset", 24), ("message", 32),
        };

        // Catches: a package and a library of two versions; a field that is missing, moved or of another
        // width in C#, so that a mass is read as a damping; a struct that is not blittable, whose copy
        // would allocate at every call.
        // Negative check (N-oracle): a table with two fields in each other's place is refused.
        [Test]
        public void AT_05_02_TheVersionAndTheLayoutOfEveryStruct()
        {
            Assert.IsNull(FirstDifference(typeof(PhysWorldDesc), 48, WorldDesc));
            Assert.IsNull(FirstDifference(typeof(PhysBodyDesc), 88, BodyDesc));
            Assert.IsNull(FirstDifference(typeof(PhysShapeDesc), 64, ShapeDesc));
            Assert.IsNull(FirstDifference(typeof(PhysBodyState), 64, BodyState));
            Assert.IsNull(FirstDifference(typeof(PhysStepReport), 32, StepReport));
            Assert.IsNull(FirstDifference(typeof(PhysErrorDetail), 256, ErrorDetail));

            var swapped = ((string, int)[])BodyDesc.Clone();
            swapped[9] = ("mass", 76);
            swapped[10] = ("angularDamping", 80);
            Assert.IsNotNull(
                FirstDifference(typeof(PhysBodyDesc), 88, swapped),
                "N-oracle: a table with mass and angularDamping swapped passes");

            Assert.IsTrue(UnsafeUtility.IsBlittable<PhysWorldDesc>());
            Assert.IsTrue(UnsafeUtility.IsBlittable<PhysBodyDesc>());
            Assert.IsTrue(UnsafeUtility.IsBlittable<PhysShapeDesc>());
            Assert.IsTrue(UnsafeUtility.IsBlittable<PhysBodyState>());
            Assert.IsTrue(UnsafeUtility.IsBlittable<PhysStepReport>());
            Assert.IsTrue(UnsafeUtility.IsBlittable<PhysErrorDetail>());

            // Version 1.0, written out; and the library itself says it.
            Assert.AreEqual(65536u, Native.AbiVersion);
            Assert.AreEqual(65536u, Native.phys_abi_version());
        }
    }
}
