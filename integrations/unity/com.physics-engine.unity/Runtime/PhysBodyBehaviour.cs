// The component that makes one body of the native library out of a GameObject: its pose comes from
// the Transform, its shapes from the list below. After that the library owns the pose, and
// PhysWorldBehaviour writes it to the Transform after every tick.
//
// The scale of the Transform is not used: the sizes below are metres.
//
// PLAN RUN OF PHASE 5: STUBS. Every body throws.

using System;
using System.Collections.Generic;
using UnityEngine;

namespace PhysicsEngine
{
    /// <summary>One shape of a body, as the inspector shows it.</summary>
    [Serializable]
    public struct PhysShapeSettings
    {
        public PhysShapeKind kind;
        [Tooltip("Sphere: radius in x. Box: half extents. Capsule: half height in x, radius in y.")]
        public Vector3 size;
        public Vector3 localPosition;
        public Quaternion localRotation;
        [Tooltip("kg/m^3. With a set mass, only the shares of the shapes.")]
        public float density;
        public float staticFriction;
        public float kineticFriction;
        public float restitution;
    }

    [AddComponentMenu("Physics Engine/Body")]
    public sealed class PhysBodyBehaviour : MonoBehaviour
    {
        public PhysWorldBehaviour world;
        public PhysBodyType bodyType = PhysBodyType.Dynamic;

        [Tooltip("Kilograms, as Rigidbody.mass. 0: from the densities of the shapes.")]
        public float mass = 1f;

        [Tooltip("Of the Transform's position, at the start.")]
        public Vector3 linearVelocity;
        [Tooltip("Radians per second, at the start.")]
        public Vector3 angularVelocity;
        public float gravityScale = 1f;
        public float linearDamping;
        public float angularDamping;
        public List<PhysShapeSettings> shapes = new List<PhysShapeSettings>();

        static Exception Stub(string name)
        {
            return new NotImplementedException("Phase 5 build run: PhysBodyBehaviour." + name);
        }

        /// <summary>The C handle, or 0 while there is no body.</summary>
        public ulong Handle
        {
            get { throw Stub(nameof(Handle)); }
        }

        /// <summary>The body as the library reported it after the last tick.</summary>
        public PhysBodyState State
        {
            get { throw Stub(nameof(State)); }
        }

        /// <summary>Sets the mass now, in kilograms; 0: from the densities of the shapes.</summary>
        public PhysStatus SetMass(float kilograms)
        {
            throw Stub(nameof(SetMass));
        }

        void OnEnable()
        {
            throw Stub(nameof(OnEnable));
        }

        void OnDisable()
        {
        }
    }
}
