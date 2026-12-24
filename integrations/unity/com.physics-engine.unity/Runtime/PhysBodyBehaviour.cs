// The component that makes one body of the native library out of a GameObject: its pose comes from
// the Transform, its shapes from the list below. After that the library owns the pose, and
// PhysWorldBehaviour writes it to the Transform after every tick.
//
// The scale of the Transform is not used: the sizes below are metres.
//
// The body is made in OnEnable and destroyed in OnDisable: version 1.0 of the interface has no call
// that switches a body off. A body that is enabled again is a new one, made from the fields below
// and the Transform as it is then.

using System;
using System.Collections.Generic;
using Unity.Collections;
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

        // The world the body was made in: the field above can be changed while the body lives.
        // None of this outlives the body, also not when the editor loads the scripts anew while the game
        // plays: OnDisable and OnEnable then make a new body.
        [NonSerialized] PhysWorldBehaviour owner;
        [NonSerialized] ulong handle;
        [NonSerialized] PhysBodyState state;
        [NonSerialized] bool reported;

        /// <summary>The C handle, or 0 while there is no body.</summary>
        public ulong Handle
        {
            get { return handle; }
        }

        /// <summary>The body as the library reported it after the last tick; before the body's first
        /// tick, as the library reports it when this is first read. All zero while there is no body
        /// or the library does not answer.</summary>
        public PhysBodyState State
        {
            get
            {
                if (handle != 0 && !reported)
                {
                    Ask();
                }
                return state;
            }
        }

        /// <summary>Sets the mass now, in kilograms; 0: from the densities of the shapes. The field
        /// <c>mass</c> follows if the library takes it. InvalidHandle while there is no body.</summary>
        public PhysStatus SetMass(float kilograms)
        {
            if (handle == 0)
            {
                return PhysStatus.InvalidHandle;
            }
            PhysStatus status = owner.World.SetMass(handle, kilograms);
            if (status == PhysStatus.Ok)
            {
                mass = kilograms;
            }
            return status;
        }

        /// <summary>The world's component gives every body its record after a tick.</summary>
        internal void Show(in PhysBodyState reportedNow)
        {
            state = reportedNow;
            reported = true;
            transform.SetPositionAndRotation(reportedNow.position, reportedNow.rotation);
        }

        /// <summary>The world is gone, and the body with it.</summary>
        internal void Forget()
        {
            handle = 0;
            owner = null;
            reported = false;
            state = default;
        }

        void Ask()
        {
            if (owner.World.CopyStates(out NativeSlice<PhysBodyState> states) != PhysStatus.Ok)
            {
                return;
            }
            for (int k = 0; k < states.Length; k++)
            {
                if (states[k].body == handle)
                {
                    state = states[k];
                    reported = true;
                    return;
                }
            }
        }

        void Refused(string what)
        {
            Debug.LogError("Physics Engine: the body of '" + name + "' was not made: " + what, this);
        }

        void OnEnable()
        {
            if (world == null)
            {
                Refused("it has no world. Give its field World a Physics Engine World");
                return;
            }
            PhysWorld native;
            try
            {
                native = world.World;
            }
            catch (PhysException refused)
            {
                Refused("its world was not made (" + refused.Message + ")");
                return;
            }
            PhysStatus status = native.CreateBody(
                new PhysBodyDesc
                {
                    bodyType = bodyType,
                    position = transform.position,
                    rotation = transform.rotation,
                    linearVelocity = linearVelocity,
                    angularVelocity = angularVelocity,
                    gravityScale = gravityScale,
                    linearDamping = linearDamping,
                    angularDamping = angularDamping,
                    mass = mass,
                    enabled = 1,
                },
                out ulong made);
            if (status != PhysStatus.Ok)
            {
                Refused("phys_body_create returned " + status);
                return;
            }
            for (int k = 0; k < shapes.Count; k++)
            {
                PhysShapeSettings shape = shapes[k];
                status = native.CreateShape(
                    made,
                    new PhysShapeDesc
                    {
                        kind = shape.kind,
                        size = shape.size,
                        localPosition = shape.localPosition,
                        localRotation = shape.localRotation,
                        density = shape.density,
                        staticFriction = shape.staticFriction,
                        kineticFriction = shape.kineticFriction,
                        restitution = shape.restitution,
                    },
                    out _);
                if (status != PhysStatus.Ok)
                {
                    // All or nothing: a body with some of its shapes would move, and wrongly.
                    native.DestroyBody(made);
                    Refused("phys_shape_create returned " + status + " for shape " + k + " of its list");
                    return;
                }
            }
            handle = made;
            owner = world;
            reported = false;
            state = default;
            owner.Register(made, this);
        }

        void OnDisable()
        {
            if (handle == 0)
            {
                return;
            }
            // The world's component is alive: when it goes, it takes the handles of its bodies first.
            owner.Unregister(handle);
            PhysStatus status = owner.World.DestroyBody(handle);
            // A poisoned world takes no change, and has been reported once already, by the call that
            // poisoned it and by its component. Its bodies go when the world is destroyed.
            if (status != PhysStatus.Ok && status != PhysStatus.WorldPoisoned)
            {
                Debug.LogError(
                    "Physics Engine: phys_body_destroy returned " + status + " for the body of '" + name + "'",
                    this);
            }
            handle = 0;
            owner = null;
            reported = false;
            state = default;
        }
    }
}
