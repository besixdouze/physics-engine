// For the scene U1 only: gives one of Unity's own Rigidbody bodies the start that its twin, a body
// of the native library, gets from its component: an angular velocity in radians per second, no
// gravity and no damping. Unity's Rigidbody has no field for a start velocity, and its angular
// damping is 0.05 unless it is set.

using UnityEngine;

[RequireComponent(typeof(Rigidbody))]
public sealed class SpinStart : MonoBehaviour
{
    [Tooltip("Radians per second, in the world's axes, as Rigidbody.angularVelocity.")]
    public Vector3 radiansPerSecond;

    void Start()
    {
        var body = GetComponent<Rigidbody>();
        body.useGravity = false;
        body.linearDamping = 0f;
        body.angularDamping = 0f;
        // Unity's default limit is 7 rad/s; the spins of the scene are below it. Raised so that
        // the limit can never be what makes a pair agree or differ.
        body.maxAngularVelocity = 50f;
        body.angularVelocity = radiansPerSecond;
    }
}
