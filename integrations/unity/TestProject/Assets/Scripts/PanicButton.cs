// For the scene U2 only: a button that makes the native library panic inside world A, with
// phys_debug_force_panic, and a readout of what follows. The library must catch the panic: the call
// returns Panic, world A is poisoned and stands still, world B goes on, and the editor lives.
//
// It measures and calls; it moves nothing.

using PhysicsEngine;
using UnityEngine;

public sealed class PanicButton : MonoBehaviour
{
    public PhysWorldBehaviour worldA;
    public PhysWorldBehaviour worldB;
    public Transform[] bodiesOfA;
    public Transform[] bodiesOfB;

    /// <summary>Set when the line "one second after the press" has been written to the Console.</summary>
    public static bool Done;

    bool pressed;
    PhysStatus returned;
    int presses;
    int ticksSince;
    bool said;
    Quaternion[] atPressA;
    Quaternion[] atPressB;
    float turnedA;
    float turnedB;

    void OnEnable()
    {
        Done = false;
    }

    /// <summary>What the button does. Public so that a check without a mouse can press it too.</summary>
    public void Press()
    {
        returned = Native.phys_debug_force_panic(worldA.World.Handle);
        presses++;
        Debug.Log("U2: press " + presses + ": phys_debug_force_panic on world A returned " + returned + " ("
            + (uint)returned + ")");
        if (pressed)
        {
            return;
        }
        pressed = true;
        ticksSince = 0;
        atPressA = Rotations(bodiesOfA);
        atPressB = Rotations(bodiesOfB);
    }

    static Quaternion[] Rotations(Transform[] bodies)
    {
        var rotations = new Quaternion[bodies.Length];
        for (int k = 0; k < bodies.Length; k++)
        {
            rotations[k] = bodies[k].rotation;
        }
        return rotations;
    }

    /// <summary>The largest turn of a body since the press, in degrees, and the smallest.</summary>
    static void Turned(Transform[] bodies, Quaternion[] atPress, out float most, out float least)
    {
        most = 0f;
        least = float.MaxValue;
        for (int k = 0; k < bodies.Length; k++)
        {
            float degrees = Turn.Degrees(atPress[k], bodies[k].rotation);
            most = Mathf.Max(most, degrees);
            least = Mathf.Min(least, degrees);
        }
    }

    void FixedUpdate()
    {
        if (pressed)
        {
            ticksSince++;
        }
    }

    void Update()
    {
        if (!pressed)
        {
            return;
        }
        Turned(bodiesOfA, atPressA, out turnedA, out _);
        Turned(bodiesOfB, atPressB, out _, out turnedB);
        // One line for the Console, about a second after the press at 50 ticks a second.
        if (!said && ticksSince >= 50)
        {
            said = true;
            Debug.Log("U2: " + ticksSince + " ticks after the press: the bodies of world A turned by at most "
                + turnedA.ToString("F3") + " degrees, the bodies of world B by at least " + turnedB.ToString("F3")
                + " degrees; status of world A: " + worldA.Status + ", of world B: " + worldB.Status);
            Done = true;
        }
    }

    void OnGUI()
    {
        var style = new GUIStyle(GUI.skin.label) { fontSize = 16, richText = true };
        var button = new GUIStyle(GUI.skin.button) { fontSize = 18 };
        GUILayout.BeginArea(new Rect(12, 8, Screen.width - 24, Screen.height - 16));
        GUILayout.Label("<b>U2: a forced panic.</b> Left: the cubes of world A. Right: the cubes of world B. "
            + "Two worlds of the native library, each with its own component.", style);
        if (GUILayout.Button("Force a panic in world A", button, GUILayout.Width(320), GUILayout.Height(40)))
        {
            Press();
        }
        GUILayout.Label("Correct after one press: the left cubes stand still at once and stay still; the right "
            + "cubes turn on; the Console has exactly one red error, which names world A and the panic; the "
            + "editor keeps running. A second press changes nothing and adds no error.", style);
        GUILayout.Label("Wrong: the editor closes or freezes; the right cubes stop too; the left cubes turn on; "
            + "no error, or a new error in every tick.", style);
        GUILayout.Label("status of world A: " + worldA.Status + ".   status of world B: " + worldB.Status + ".",
            style);
        if (pressed)
        {
            bool right = turnedA == 0f && (ticksSince < 5 || turnedB > 0f)
                && worldB.Status == PhysStatus.Ok && returned != PhysStatus.Ok;
            GUILayout.Label("presses: " + presses + ". The last call returned " + returned + " (" + (uint)returned
                + "). Since the first press: world A turned by " + turnedA.ToString("F3") + " degrees, world B by "
                + turnedB.ToString("F3") + " degrees.  "
                + (right ? "<color=lime><b>CORRECT so far</b></color>" : "<color=red><b>WRONG</b></color>"), style);
        }
        GUILayout.EndArea();
    }
}
