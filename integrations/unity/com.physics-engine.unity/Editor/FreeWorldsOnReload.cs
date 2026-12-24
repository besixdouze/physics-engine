// Frees every native world of this package before the editor throws the C# side away, which it does
// when scripts are compiled again and when play mode begins. The native library stays loaded over such
// a reload, so a world that nobody frees would keep one of the 64 places of the process until the
// editor is closed (docs/phases/phase-05/P05-gate-REVIEW.md, finding M2).
//
// This assembly exists in the editor only, because only the editor loads scripts anew. The code that a
// built game runs is the runtime assembly, the same in both: there a component that is enabled and
// has no world makes one (PhysWorldBehaviour.OnEnable), and that is how the scene goes on.
//
// The worlds are freed when the scripts' domain is unloaded, and not at beforeAssemblyReload: that
// comes before the OnDisable of the components, and an OnDisable may still use its world, or make one.

using System;
using System.Threading;
using UnityEditor;
using UnityEngine;

namespace PhysicsEngine.EditorSide
{
    [InitializeOnLoad]
    static class FreeWorldsOnReload
    {
        const string FreedInPlay = "PhysicsEngine.FreedInPlay";
        /// <summary>How long a world may still be in use by a call on another thread.</summary>
        const int WaitMilliseconds = 2000;

        static FreeWorldsOnReload()
        {
            AssemblyReloadEvents.beforeAssemblyReload += Count;
            AssemblyReloadEvents.afterAssemblyReload += Tell;
            AppDomain.CurrentDomain.DomainUnload += (sender, arguments) => Free();
        }

        /// <summary>Notes for the next load of the scripts how many worlds go. Entering play mode is a
        /// reload too, but nothing plays yet then, and nothing is lost.</summary>
        static void Count()
        {
            SessionState.SetInt(FreedInPlay, EditorApplication.isPlaying ? PhysWorld.Living().Length : 0);
        }

        static void Free()
        {
            foreach (PhysWorld world in PhysWorld.Living())
            {
                for (int waited = 0; ; waited++)
                {
                    try
                    {
                        world.Dispose();
                        break;
                    }
                    catch (PhysException refused)
                    {
                        // Busy: a thread is still in a call on this world.
                        if (refused.Status != PhysStatus.Busy || waited >= WaitMilliseconds)
                        {
                            Debug.LogError("Physics Engine: a native world was not freed before the scripts "
                                + "were loaded anew (" + refused.Message + "). It keeps its place until the "
                                + "editor is closed.");
                            break;
                        }
                        Thread.Sleep(1);
                    }
                }
            }
        }

        /// <summary>One line for each reload, whatever the number of worlds and bodies.</summary>
        static void Tell()
        {
            int freed = SessionState.GetInt(FreedInPlay, 0);
            SessionState.SetInt(FreedInPlay, 0);
            if (freed > 0)
            {
                Debug.LogWarning("Physics Engine: the scripts were loaded anew while the game plays. " + freed
                    + " native world(s) were freed. Every world component has made a new world, or makes one when "
                    + "it is enabled, and its bodies start again: from their Transforms as they are now, with the "
                    + "velocities and the mass in their fields. A PhysWorld that a script made itself is gone.");
            }
        }
    }
}
