// For the scenes U1 and U2 only: gives a renderer its colour when the scene starts, so that the
// scenes need no material files.

using UnityEngine;

public sealed class Tint : MonoBehaviour
{
    public Color color = Color.white;

    void Awake()
    {
        GetComponent<Renderer>().material.color = color;
    }
}
