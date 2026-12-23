// For the scene U1 only: says on the screen, and twice in the Console, how far the two bodies of
// each pair are apart in rotation. It measures; it moves nothing.
//
// Left in the scene: bodies of the native library (Physics Engine Body). Right: Unity's own
// Rigidbody bodies with the same tilt and the same spin. Every body is a cube of even density, so
// its three moments are equal and it keeps its spin: each pair must turn the same way at the same
// speed, for as long as the scene runs.

using System.Text;
using PhysicsEngine;
using UnityEngine;

public sealed class PairReadout : MonoBehaviour
{
    public PhysWorldBehaviour world;
    public Transform[] library;
    public Transform[] unity;

    [Tooltip("Degrees between the two rotations of a pair above which the screen says WRONG.")]
    public float allowedDegrees = 2f;

    /// <summary>Set when the second line has been written to the Console.</summary>
    public static bool Done;

    int ticks;
    int said;
    float largestEver;
    readonly float[] now = new float[16];

    void OnEnable()
    {
        Done = false;
    }

    void FixedUpdate()
    {
        // This runs before Unity's own physics makes its step of this tick, and after the library
        // made its: so the comparison is made in Update, when both have made the same number.
        ticks++;
    }

    void Update()
    {
        float largest = 0f;
        for (int k = 0; k < library.Length && k < now.Length; k++)
        {
            now[k] = Turn.Degrees(library[k].rotation, unity[k].rotation);
            largest = Mathf.Max(largest, now[k]);
        }
        largestEver = Mathf.Max(largestEver, largest);
        // Two lines for the Console, once each: after about 5 and about 30 seconds at 50 ticks a second.
        if ((said == 0 && ticks >= 250) || (said == 1 && ticks >= 1500))
        {
            Say();
            said++;
            Done = said == 2;
        }
    }

    void Say()
    {
        var text = new StringBuilder("U1 after " + ticks + " ticks of " + Time.fixedDeltaTime + " s: ");
        for (int k = 0; k < library.Length; k++)
        {
            text.Append("pair " + (k + 1) + " differs by " + now[k].ToString("F3") + " degrees; ");
        }
        text.Append("largest so far " + largestEver.ToString("F3") + " degrees (allowed " + allowedDegrees
            + "); the world's status is " + world.Status);
        Debug.Log(text.ToString());
    }

    void OnGUI()
    {
        bool right = largestEver <= allowedDegrees && world.Status == PhysStatus.Ok;
        var style = new GUIStyle(GUI.skin.label) { fontSize = 16, richText = true };
        GUILayout.BeginArea(new Rect(12, 8, Screen.width - 24, Screen.height - 16));
        GUILayout.Label("<b>U1: tilted spins.</b> Left column: bodies of this library. Right column: "
            + "Unity's own Rigidbody bodies with the same tilt and spin.", style);
        GUILayout.Label("Correct: in every row the two cubes turn the same way at the same speed, and "
            + "their red and white sticks point the same way at every moment.", style);
        GUILayout.Label("Wrong: a left cube turns the other way round, turns as in a mirror, stands "
            + "still, or runs ahead of or behind its neighbour.", style);
        for (int k = 0; k < library.Length; k++)
        {
            GUILayout.Label("row " + (k + 1) + ": the two rotations differ by " + now[k].ToString("F3")
                + " degrees", style);
        }
        GUILayout.Label("largest difference so far: " + largestEver.ToString("F3") + " degrees (allowed: "
            + allowedDegrees + "). World status: " + world.Status + ".  "
            + (right ? "<color=lime><b>CORRECT so far</b></color>" : "<color=red><b>WRONG</b></color>"), style);
        GUILayout.EndArea();
    }
}
