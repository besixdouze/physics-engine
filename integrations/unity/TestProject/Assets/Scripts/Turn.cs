// For the readouts of the scenes U1 and U2: the angle between two rotations. It measures only.

using System;
using UnityEngine;

public static class Turn
{
    /// <summary>The angle between two rotations, in degrees. Exactly 0 when the two are the same four
    /// numbers. Unity's own Quaternion.Angle is not used: it answers 0 for every angle below about
    /// 0.16 degrees, which would hide a small drift and a slow turn.</summary>
    public static float Degrees(Quaternion a, Quaternion b)
    {
        if (a.x == b.x && a.y == b.y && a.z == b.z && a.w == b.w)
        {
            return 0f;
        }
        // The rotation that leads from a to b: its vector part is as long as the sine of half the
        // angle, and its w is the cosine. The arc tangent of the two is exact for small angles too.
        Quaternion step = Quaternion.Inverse(a) * b;
        double sine = Math.Sqrt((double)step.x * step.x + (double)step.y * step.y + (double)step.z * step.z);
        return (float)(2.0 * Math.Atan2(sine, Math.Abs((double)step.w)) * (180.0 / Math.PI));
    }
}
