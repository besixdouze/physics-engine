// Builds the two scenes of docs/phases/phase-05/PLAN.md section 12, E10, and saves them under
// Assets/Scenes. The scene files are in git; this script is how they were made, and makes them
// again:
//
//     Unity.exe -batchmode -projectPath integrations/unity/TestProject -executeMethod MakeScenes.All -quit
//
// Nothing here is physics: it places objects and fills in the fields of components.

using PhysicsEngine;
using UnityEditor;
using UnityEditor.SceneManagement;
using UnityEngine;
using UnityEngine.SceneManagement;

public static class MakeScenes
{
    public const string TiltedSpinsPath = "Assets/Scenes/U1_TiltedSpins.unity";
    public const string ForcedPanicPath = "Assets/Scenes/U2_ForcedPanic.unity";

    static readonly Color OfTheLibrary = new Color(0.25f, 0.55f, 1f);
    static readonly Color OfUnity = new Color(1f, 0.6f, 0.2f);
    static readonly Color OfWorldB = new Color(0.4f, 0.85f, 0.45f);

    // A tilt in degrees (Unity's Euler angles) and a spin in radians per second, for each row. One
    // spin about each axis and one about none of them: a conversion that is wrong for one axis only
    // shows in its row.
    static readonly Vector3[] Tilts =
    {
        new Vector3(20f, 0f, 35f), new Vector3(0f, 30f, 20f), new Vector3(25f, 40f, 0f), new Vector3(30f, 20f, 10f),
    };

    static readonly Vector3[] Spins =
    {
        new Vector3(0f, 2f, 0f), new Vector3(2f, 0f, 0f), new Vector3(0f, 0f, 2f), new Vector3(1.2f, -1f, 1.4f),
    };

    public static void All()
    {
        if (!AssetDatabase.IsValidFolder("Assets/Scenes"))
        {
            AssetDatabase.CreateFolder("Assets", "Scenes");
        }
        TiltedSpins();
        ForcedPanic();
        AssetDatabase.SaveAssets();
        Debug.Log("MakeScenes: wrote " + TiltedSpinsPath + " and " + ForcedPanicPath);
    }

    static void CameraAndLight(float distance)
    {
        var eye = new GameObject("Main Camera") { tag = "MainCamera" };
        // Above the middle of the cubes, so that the top of the picture is free for the text.
        eye.transform.position = new Vector3(0f, 1.6f, -distance);
        var camera = eye.AddComponent<Camera>();
        camera.clearFlags = CameraClearFlags.SolidColor;
        camera.backgroundColor = new Color(0.12f, 0.13f, 0.16f);
        camera.fieldOfView = 40f;
        var lamp = new GameObject("Directional Light");
        lamp.transform.rotation = Quaternion.Euler(40f, -30f, 0f);
        var light = lamp.AddComponent<Light>();
        light.type = LightType.Directional;
        light.intensity = 1.1f;
    }

    static void Stick(Transform of, Vector3 at, Vector3 size, Color color)
    {
        GameObject stick = GameObject.CreatePrimitive(PrimitiveType.Cube);
        stick.name = "stick";
        // Only to be seen: a collider here would change the moments of a Rigidbody.
        Object.DestroyImmediate(stick.GetComponent<Collider>());
        stick.transform.SetParent(of, false);
        stick.transform.localPosition = at;
        stick.transform.localScale = size;
        stick.AddComponent<Tint>().color = color;
    }

    /// <summary>A cube of 1 m with a red stick out of its +X face and a white one out of its +Y
    /// face, so that the eye sees which way it turns.</summary>
    static GameObject Cube(string name, Vector3 at, Vector3 tilt, Color color)
    {
        GameObject cube = GameObject.CreatePrimitive(PrimitiveType.Cube);
        cube.name = name;
        cube.transform.SetPositionAndRotation(at, Quaternion.Euler(tilt));
        cube.AddComponent<Tint>().color = color;
        Stick(cube.transform, new Vector3(0.75f, 0f, 0f), new Vector3(0.5f, 0.12f, 0.12f), Color.red);
        Stick(cube.transform, new Vector3(0f, 0.75f, 0f), new Vector3(0.12f, 0.5f, 0.12f), Color.white);
        return cube;
    }

    /// <summary>A cube that the native library moves: no Unity collider, one box shape of the same
    /// size, and the spin as its start.</summary>
    static GameObject LibraryCube(string name, PhysWorldBehaviour world, Vector3 at, Vector3 tilt, Vector3 spin,
        Color color)
    {
        GameObject cube = Cube(name, at, tilt, color);
        Object.DestroyImmediate(cube.GetComponent<Collider>());
        var body = cube.AddComponent<PhysBodyBehaviour>();
        body.world = world;
        body.bodyType = PhysBodyType.Dynamic;
        body.mass = 1f;
        body.angularVelocity = spin;
        body.shapes.Add(new PhysShapeSettings
        {
            kind = PhysShapeKind.Box,
            size = new Vector3(0.5f, 0.5f, 0.5f),
            localRotation = Quaternion.identity,
            density = 1000f,
        });
        return cube;
    }

    static PhysWorldBehaviour World(string name)
    {
        var world = new GameObject(name).AddComponent<PhysWorldBehaviour>();
        // Free flight: nothing collides yet, so with gravity the cubes would fall out of view.
        world.gravity = Vector3.zero;
        return world;
    }

    static void TiltedSpins()
    {
        Scene scene = EditorSceneManager.NewScene(NewSceneSetup.EmptyScene, NewSceneMode.Single);
        CameraAndLight(17f);
        PhysWorldBehaviour world = World("World (this library)");
        var library = new Transform[Tilts.Length];
        var unity = new Transform[Tilts.Length];
        for (int row = 0; row < Tilts.Length; row++)
        {
            float height = 3.3f - 2.2f * row;
            library[row] = LibraryCube(
                "row " + (row + 1) + ", this library", world, new Vector3(-1.6f, height, 0f), Tilts[row], Spins[row],
                OfTheLibrary).transform;
            GameObject twin = Cube(
                "row " + (row + 1) + ", Unity's Rigidbody", new Vector3(1.6f, height, 0f), Tilts[row], OfUnity);
            var body = twin.AddComponent<Rigidbody>();
            body.mass = 1f;
            body.useGravity = false;
            body.linearDamping = 0f;
            body.angularDamping = 0f;
            twin.AddComponent<SpinStart>().radiansPerSecond = Spins[row];
            unity[row] = twin.transform;
        }
        var readout = new GameObject("Readout").AddComponent<PairReadout>();
        readout.world = world;
        readout.library = library;
        readout.unity = unity;
        EditorSceneManager.SaveScene(scene, TiltedSpinsPath);
    }

    static void ForcedPanic()
    {
        Scene scene = EditorSceneManager.NewScene(NewSceneSetup.EmptyScene, NewSceneMode.Single);
        CameraAndLight(17f);
        PhysWorldBehaviour worldA = World("World A");
        PhysWorldBehaviour worldB = World("World B");
        var bodiesOfA = new Transform[3];
        var bodiesOfB = new Transform[3];
        for (int row = 0; row < 3; row++)
        {
            float height = 1.2f - 2.2f * row;
            bodiesOfA[row] = LibraryCube(
                "world A, cube " + (row + 1), worldA, new Vector3(-1.6f, height, 0f), Tilts[row], Spins[row],
                OfTheLibrary).transform;
            bodiesOfB[row] = LibraryCube(
                "world B, cube " + (row + 1), worldB, new Vector3(1.6f, height, 0f), Tilts[row], Spins[row],
                OfWorldB).transform;
        }
        var button = new GameObject("Panic button").AddComponent<PanicButton>();
        button.worldA = worldA;
        button.worldB = worldB;
        button.bodiesOfA = bodiesOfA;
        button.bodiesOfB = bodiesOfB;
        EditorSceneManager.SaveScene(scene, ForcedPanicPath);
    }
}
