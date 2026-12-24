// Scripts that are loaded anew while the game plays (finding M2 of docs/phases/phase-05/P05-gate-REVIEW.md;
// gate item G5.2). The editor then throws away every C# object and makes the components again from what it kept
// of them. The native library stays loaded, so a world that nobody destroys keeps one of the 64 places of the
// process until the editor is closed.
//
// The tests enter play mode by themselves and ask for a reload with the call the editor's own menus use. A
// reload also throws away the test's own variables: only the place in the method is kept. So everything that
// must survive is in SessionState or is looked up again by its name.

using System.Collections;
using NUnit.Framework;
using UnityEditor;
using UnityEditor.SceneManagement;
using UnityEngine;
using UnityEngine.TestTools;

namespace PhysicsEngine.Tests
{
    /// <summary>Counts the lines of the package about a reload. It is set up before the first component is
    /// made again, in every new load of the scripts.</summary>
    [InitializeOnLoad]
    static class ReloadLines
    {
        const string Key = "PhysicsEngine.Tests.ReloadLines";

        static ReloadLines()
        {
            Application.logMessageReceived += (text, stack, type) =>
            {
                if (type == LogType.Warning && text.StartsWith("Physics Engine: the scripts were loaded anew"))
                {
                    Count++;
                }
            };
        }

        public static int Count
        {
            get { return SessionState.GetInt(Key, 0); }
            set { SessionState.SetInt(Key, value); }
        }
    }

    public unsafe class ScriptReloadTests
    {
        const int Places = 64;
        /// <summary>More than there are places: one world lost at each would use them all up.</summary>
        const int Reloads = 72;
        const string Done = "PhysicsEngine.Tests.Reloads";
        const string FreeAtStart = "PhysicsEngine.Tests.FreeAtStart";
        const double WaitSeconds = 20.0;

        static readonly Vector3 Spin = new Vector3(0.5f, 1f, 1.5f);

        /// <summary>How many worlds can still be made: makes them and takes them away again.</summary>
        static int FreePlaces()
        {
            var made = new ulong[Places + 1];
            int count = 0;
            var desc = new PhysWorldDesc
            {
                structSize = (uint)sizeof(PhysWorldDesc),
                convention = PhysConvention.Unity,
                tickNanos = 16666667,
                substeps = 1,
                maxBodies = 1,
                maxShapes = 1,
                maxPairs = 1,
            };
            PhysStatus last = PhysStatus.Ok;
            while (count < made.Length)
            {
                last = Native.phys_world_create(Native.AbiVersion, desc, out ulong world);
                if (last != PhysStatus.Ok)
                {
                    break;
                }
                made[count++] = world;
            }
            for (int k = 0; k < count; k++)
            {
                Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(made[k]));
            }
            Assert.AreEqual(PhysStatus.CapacityExceeded, last, "what ends the count of the free places");
            return count;
        }

        static PhysWorldBehaviour MakeWorld(string name)
        {
            var world = new GameObject(name).AddComponent<PhysWorldBehaviour>();
            world.gravity = new Vector3(0f, -2f, 0f);
            world.maxBodies = 8;
            world.maxShapes = 8;
            world.maxPairs = 64;
            return world;
        }

        static void MakeBody(string name, PhysWorldBehaviour world, Vector3 position)
        {
            var made = new GameObject(name);
            made.transform.SetPositionAndRotation(position, Quaternion.Euler(10f, 20f, 30f));
            var body = made.AddComponent<PhysBodyBehaviour>();
            body.world = world;
            body.angularVelocity = Spin;
            body.shapes.Add(new PhysShapeSettings
            {
                kind = PhysShapeKind.Box,
                size = new Vector3(0.2f, 0.3f, 0.4f),
                localRotation = Quaternion.identity,
                density = 1000f,
            });
        }

        static T Named<T>(string name) where T : Component
        {
            // Also those that are not active, which GameObject.Find leaves out.
            foreach (T found in Object.FindObjectsByType<T>(FindObjectsInactive.Include, FindObjectsSortMode.None))
            {
                if (found.name == name)
                {
                    return found;
                }
            }
            Assert.Fail("there is no " + typeof(T).Name + " on an object '" + name + "'");
            return null;
        }

        [UnityTearDown]
        public IEnumerator BackToEditMode()
        {
            if (EditorApplication.isPlaying)
            {
                yield return new ExitPlayMode();
            }
            EditorSceneManager.NewScene(NewSceneSetup.EmptyScene, NewSceneMode.Single);
        }

        // Catches: native worlds that nobody frees when the scripts are loaded anew (after 30 reloads the build
        // run's package had no place left, and no world could be made until the editor was closed); a component
        // that has no world afterwards and still says Ok; a scene that stands still after a reload; bodies that
        // start again without a word in the Console, or with a word for each body.
        // Negative check (N-oracle): the world is another one after each reload, so there was a reload and the
        // world did not simply live on; the count of free places sees one world more or less.
        [UnityTest, Timeout(1200000)]
        public IEnumerator AT_05_02_AScriptReloadFreesEveryWorldAndTheSceneGoesOn()
        {
            EditorSceneManager.NewScene(NewSceneSetup.EmptyScene, NewSceneMode.Single);
            int before = FreePlaces();
            using (new PhysWorld(new PhysWorldDesc { tickNanos = 16666667, substeps = 1 }))
            {
                Assert.AreEqual(before - 1, FreePlaces(), "N-oracle: one world more is one place less");
            }
            PhysWorldBehaviour world = MakeWorld("world");
            MakeBody("body 0", world, new Vector3(1f, 2f, 3f));
            MakeBody("body 1", world, new Vector3(-1f, 2f, 3f));
            // A world without a body: nothing asks for it after a reload but its own component.
            MakeWorld("empty world");
            SessionState.SetInt(Done, 0);
            SessionState.SetInt("PhysicsEngine.Tests.Before", before);

            yield return new EnterPlayMode();

            Assert.AreEqual(PhysStatus.Ok, Named<PhysWorldBehaviour>("world").Status);
            SessionState.SetInt(FreeAtStart, FreePlaces());
            ReloadLines.Count = 0;
            Assert.AreEqual(
                SessionState.GetInt("PhysicsEngine.Tests.Before", 0) - 2, SessionState.GetInt(FreeAtStart, 0),
                "two components have two worlds");

            while (SessionState.GetInt(Done, 0) < Reloads)
            {
                // A world that a script made by itself and never disposes.
                var loose = new PhysWorld(new PhysWorldDesc { tickNanos = 16666667, substeps = 1 });
                Assert.AreNotEqual(0ul, loose.Handle);
                SessionState.SetString("PhysicsEngine.Tests.Last", Named<PhysWorldBehaviour>("world").World.Handle.ToString());

                EditorUtility.RequestScriptReload();
                yield return new WaitForDomainReload();

                SessionState.SetInt(Done, SessionState.GetInt(Done, 0) + 1);
                string at = "after reload " + SessionState.GetInt(Done, 0);
                Assert.AreEqual(SessionState.GetInt(FreeAtStart, 0), FreePlaces(), "free places " + at);
                foreach (string name in new[] { "world", "empty world" })
                {
                    PhysWorldBehaviour one = Named<PhysWorldBehaviour>(name);
                    Assert.AreEqual(PhysStatus.Ok, one.Status, name + " " + at);
                    Assert.AreNotEqual(0ul, one.World.Handle, name + " " + at);
                }
                Assert.AreNotEqual(
                    SessionState.GetString("PhysicsEngine.Tests.Last", ""),
                    Named<PhysWorldBehaviour>("world").World.Handle.ToString(), "N-oracle: the world " + at);
                Assert.AreEqual(SessionState.GetInt(Done, 0), ReloadLines.Count, "lines in the Console " + at);

                // The scene moves again: the tick goes on, and the bodies fall and turn.
                float[] height = { 0f, 0f };
                var turn = new Quaternion[2];
                for (int k = 0; k < 2; k++)
                {
                    var body = Named<PhysBodyBehaviour>("body " + k);
                    Assert.AreNotEqual(0ul, body.Handle, "body " + k + " " + at);
                    height[k] = body.transform.position.y;
                    turn[k] = body.transform.rotation;
                }
                ulong tick = Named<PhysWorldBehaviour>("world").World.Tick;
                double ends = EditorApplication.timeSinceStartup + WaitSeconds;
                while (Named<PhysWorldBehaviour>("world").World.Tick < tick + 2
                    && EditorApplication.timeSinceStartup < ends)
                {
                    yield return null;
                }
                Assert.GreaterOrEqual(Named<PhysWorldBehaviour>("world").World.Tick, tick + 2, "ticks " + at);
                Assert.Greater(Named<PhysWorldBehaviour>("empty world").World.Tick, 0ul, "the empty world " + at);
                for (int k = 0; k < 2; k++)
                {
                    var body = Named<PhysBodyBehaviour>("body " + k);
                    Assert.Less(body.transform.position.y, height[k], "body " + k + " does not fall " + at);
                    Assert.IsFalse(turn[k].Equals(body.transform.rotation), "body " + k + " does not turn " + at);
                }
            }
            Debug.Log("Script reloads: " + SessionState.GetInt(Done, 0) + "; free places at the start "
                + SessionState.GetInt(FreeAtStart, 0) + ", at the end " + FreePlaces() + "; lines in the Console "
                + ReloadLines.Count);

            yield return new ExitPlayMode();

            Assert.AreEqual(
                SessionState.GetInt("PhysicsEngine.Tests.Before", 0), FreePlaces(), "free places after Play");
        }

        // Catches: the world of a component that is switched off at the moment of the reload, which hears of
        // nothing and frees nothing; a component without a world that says Ok; one that never gets a world again.
        // Negative check (N-oracle): before the reload both have a world, and once they are on again they have
        // another one that steps.
        [UnityTest, Timeout(300000)]
        public IEnumerator AT_05_02_AScriptReloadFreesTheWorldsOfComponentsThatAreOff()
        {
            EditorSceneManager.NewScene(NewSceneSetup.EmptyScene, NewSceneMode.Single);
            SessionState.SetInt("PhysicsEngine.Tests.Before", FreePlaces());
            MakeWorld("disabled");
            MakeWorld("inactive");

            yield return new EnterPlayMode();

            Assert.AreNotEqual(0ul, Named<PhysWorldBehaviour>("disabled").World.Handle, "N-oracle");
            Assert.AreNotEqual(0ul, Named<PhysWorldBehaviour>("inactive").World.Handle, "N-oracle");
            Named<PhysWorldBehaviour>("disabled").enabled = false;
            Named<PhysWorldBehaviour>("inactive").gameObject.SetActive(false);
            Assert.AreEqual(
                SessionState.GetInt("PhysicsEngine.Tests.Before", 0) - 2, FreePlaces(),
                "N-oracle: a component that is switched off keeps its world");

            EditorUtility.RequestScriptReload();
            yield return new WaitForDomainReload();

            Assert.AreEqual(
                SessionState.GetInt("PhysicsEngine.Tests.Before", 0), FreePlaces(), "free places after the reload");
            Assert.AreNotEqual(PhysStatus.Ok, Named<PhysWorldBehaviour>("disabled").Status, "it has no world");
            Assert.AreNotEqual(PhysStatus.Ok, Named<PhysWorldBehaviour>("inactive").Status, "it has no world");

            Named<PhysWorldBehaviour>("disabled").enabled = true;
            Named<PhysWorldBehaviour>("inactive").gameObject.SetActive(true);
            foreach (string name in new[] { "disabled", "inactive" })
            {
                Assert.AreEqual(PhysStatus.Ok, Named<PhysWorldBehaviour>(name).Status, name + ", on again");
                double ends = EditorApplication.timeSinceStartup + WaitSeconds;
                while (Named<PhysWorldBehaviour>(name).World.Tick < 1 && EditorApplication.timeSinceStartup < ends)
                {
                    yield return null;
                }
                Assert.GreaterOrEqual(Named<PhysWorldBehaviour>(name).World.Tick, 1ul, name + ", on again");
            }

            yield return new ExitPlayMode();

            Assert.AreEqual(
                SessionState.GetInt("PhysicsEngine.Tests.Before", 0), FreePlaces(), "free places after Play");
        }
    }
}
