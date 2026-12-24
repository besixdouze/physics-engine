// A world component that never was active (finding m2 of docs/phases/phase-05/P05-gate-REVIEW.md; D-053 point 10
// and D-054). Unity calls OnDestroy only on a component whose Awake ran. So a world that such a component made
// would have nobody to free it and would keep one of the 64 places until the process ends.

using System.Collections;
using NUnit.Framework;
using UnityEngine;
using UnityEngine.TestTools;

namespace PhysicsEngine.Tests
{
    public unsafe class NeverActiveTests
    {
        const int Places = 64;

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
            while (count < made.Length
                && Native.phys_world_create(Native.AbiVersion, desc, out ulong world) == PhysStatus.Ok)
            {
                made[count++] = world;
            }
            for (int k = 0; k < count; k++)
            {
                Assert.AreEqual(PhysStatus.Ok, Native.phys_world_destroy(made[k]));
            }
            return count;
        }

        static void Refuses(PhysWorldBehaviour world, string text, string what)
        {
            for (int time = 0; time < 2; time++)
            {
                var refused = Assert.Throws<PhysException>(() => { PhysWorld made = world.World; }, what);
                Assert.AreEqual(PhysStatus.InvalidHandle, refused.Status, what);
                StringAssert.Contains(text, refused.Message, what);
                Assert.AreNotEqual(PhysStatus.Ok, world.Status, what + ": Status");
            }
        }

        // Catches: a world made for a component that Unity never tells of its end (the review's three such
        // components took the free places from 62 to 59 for the life of the process); a refusal that does not say
        // what is wrong; a copy of an active component that takes over the mark of the first; a component that is
        // refused for ever, also after it became active; one that gives a world after its end.
        // Negative check (N-oracle): once active, the same component has a world, that world takes one place, and
        // the place is given back.
        [UnityTest]
        public IEnumerator AT_05_02_AWorldComponentThatWasNeverActiveGivesNoWorld()
        {
            int before = FreePlaces();
            var parent = new GameObject("a parent that is off");
            parent.SetActive(false);

            var off = new GameObject("off");
            off.SetActive(false);
            var self = off.AddComponent<PhysWorldBehaviour>();
            Refuses(self, "never active", "its own object is off");

            var child = new GameObject("child");
            child.transform.SetParent(parent.transform);
            var under = child.AddComponent<PhysWorldBehaviour>();
            Refuses(under, "never active", "its parent is off");

            var first = new GameObject("first").AddComponent<PhysWorldBehaviour>();
            Assert.AreNotEqual(0ul, first.World.Handle, "N-oracle: an active component");
            Assert.AreEqual(before - 1, FreePlaces(), "N-oracle: one world is one place");
            var copy = Object.Instantiate(first, parent.transform);
            Refuses(copy, "never active", "a copy of an active one, under a parent that is off");
            Assert.AreEqual(before - 1, FreePlaces(), "refused, and yet a world was made");

            // A component that was active and is off now keeps its world: OnDestroy will come.
            first.gameObject.SetActive(false);
            Assert.AreNotEqual(0ul, first.World.Handle, "N-oracle: active before, off now");

            // The first time on, the refused one gets its world.
            off.SetActive(true);
            Assert.AreEqual(PhysStatus.Ok, self.Status, "N-oracle: on");
            Assert.AreNotEqual(0ul, self.World.Handle, "N-oracle: on");
            Assert.AreEqual(before - 2, FreePlaces(), "N-oracle: two worlds");

            Object.Destroy(parent);
            Object.Destroy(off);
            Object.Destroy(first.gameObject);
            yield return null;
            Refuses(self, "destroyed", "destroyed, active before");
            Refuses(under, "destroyed", "destroyed, never active");
            Assert.AreEqual(before, FreePlaces(), "every place is free again");
        }
    }
}
