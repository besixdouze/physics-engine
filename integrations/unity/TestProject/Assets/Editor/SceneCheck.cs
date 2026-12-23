// Runs the two scenes of Assets/Scenes in play mode without a window and without a person, and
// writes what they measured into the editor's log. It is how the build run looked at the scenes
// before the user does; it is not a test of the gate and it decides nothing.
//
//     Unity.exe -batchmode -nographics -projectPath integrations/unity/TestProject
//               -executeMethod SceneCheck.Run -logFile <file>
//
// No -quit: this script ends the editor itself. Every line it writes starts with "SceneCheck:".
// In U2 it presses the button twice, by calling the method the button calls.
//
// Entering play mode loads the scripts anew, so what is to be done next is kept in the session's
// state and picked up by the static constructor.

using UnityEditor;
using UnityEditor.SceneManagement;
using UnityEngine;

[InitializeOnLoad]
public static class SceneCheck
{
    const string Step = "SceneCheck.Step";
    const string Errors = "SceneCheck.Errors";
    const double TimeLimitSeconds = 300.0;

    static readonly string[] Scenes = { MakeScenes.TiltedSpinsPath, MakeScenes.ForcedPanicPath };

    static double since = -1.0;
    static bool pressedOnce;
    static bool pressedTwice;
    static int errorsAtSecondPress;

    static SceneCheck()
    {
        if (SessionState.GetInt(Step, -1) >= 0)
        {
            EditorApplication.update += Watch;
            Application.logMessageReceived += Count;
        }
    }

    public static void Run()
    {
        Debug.Log("SceneCheck: Unity " + Application.unityVersion + "; two scenes, in play mode");
        Begin(0);
        EditorApplication.update += Watch;
        Application.logMessageReceived += Count;
    }

    static void Begin(int step)
    {
        SessionState.SetInt(Step, step);
        SessionState.SetInt(Errors, 0);
        EditorSceneManager.OpenScene(Scenes[step]);
        Debug.Log("SceneCheck: opened " + Scenes[step] + "; entering play mode");
        EditorApplication.EnterPlaymode();
    }

    static void Count(string condition, string stackTrace, LogType type)
    {
        if (type == LogType.Error || type == LogType.Exception || type == LogType.Assert)
        {
            SessionState.SetInt(Errors, SessionState.GetInt(Errors, 0) + 1);
        }
    }

    static void End(int code)
    {
        SessionState.SetInt(Step, -1);
        EditorApplication.Exit(code);
    }

    static void Watch()
    {
        int step = SessionState.GetInt(Step, -1);
        if (step < 0)
        {
            return;
        }
        if (since < 0.0)
        {
            since = EditorApplication.timeSinceStartup;
        }
        if (EditorApplication.timeSinceStartup - since > TimeLimitSeconds)
        {
            Debug.Log("SceneCheck: FAILED: " + Scenes[step] + " was not done after " + TimeLimitSeconds + " s");
            End(3);
            return;
        }
        if (!EditorApplication.isPlaying)
        {
            // Back in edit mode after a scene: the next one, or the end.
            if (!EditorApplication.isPlayingOrWillChangePlaymode && SessionState.GetBool(Step + ".Left", false))
            {
                SessionState.SetBool(Step + ".Left", false);
                if (step + 1 < Scenes.Length)
                {
                    since = -1.0;
                    Begin(step + 1);
                }
                else
                {
                    Debug.Log("SceneCheck: both scenes were run");
                    End(0);
                }
            }
            return;
        }
        bool done = step == 0 ? PairReadout.Done : Panic();
        if (done)
        {
            Debug.Log("SceneCheck: " + Scenes[step] + " is done; errors and exceptions in the Console while it "
                + "played: " + SessionState.GetInt(Errors, 0));
            SessionState.SetBool(Step + ".Left", true);
            EditorApplication.ExitPlaymode();
        }
    }

    /// <summary>U2: one press after 100 ticks, a second one 100 ticks later, and done 100 ticks after that.</summary>
    static bool Panic()
    {
        var button = Object.FindFirstObjectByType<PanicButton>();
        if (button == null)
        {
            return false;
        }
        int tick = Mathf.RoundToInt(Time.fixedTime / Time.fixedDeltaTime);
        if (!pressedOnce && tick >= 100)
        {
            pressedOnce = true;
            Debug.Log("SceneCheck: errors before the first press: " + SessionState.GetInt(Errors, 0)
                + "; pressing at tick " + tick);
            button.Press();
        }
        if (pressedOnce && !pressedTwice && tick >= 200)
        {
            pressedTwice = true;
            errorsAtSecondPress = SessionState.GetInt(Errors, 0);
            Debug.Log("SceneCheck: errors after the first press and 100 ticks: " + errorsAtSecondPress
                + "; pressing again at tick " + tick);
            button.Press();
        }
        if (pressedTwice && tick >= 300)
        {
            Debug.Log("SceneCheck: errors added by the second press and 100 more ticks: "
                + (SessionState.GetInt(Errors, 0) - errorsAtSecondPress) + "; at tick " + tick + " the status of "
                + "world A is " + button.worldA.Status + " and of world B " + button.worldB.Status);
            return PanicButton.Done;
        }
        return false;
    }
}
