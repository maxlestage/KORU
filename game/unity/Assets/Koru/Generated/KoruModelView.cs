// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.Rendering;

namespace Koru
{
    /// A model drawn by the Rust presentation (koru-view): one object per part, each moved
    /// every frame by the pose Rust computes. Root → Body (effects) → parts.
    public sealed class KoruModelView
    {
        public readonly GameObject Root;
        public readonly Transform Body;
        /// For a place: sky, fog, sun, ambient and camera (27 floats); null otherwise.
        public float[] Environment;
        readonly List<Transform> parts = new List<Transform>();
        readonly List<Vector3> pivots = new List<Vector3>();
        readonly List<Vector3> anims = new List<Vector3>();
        static readonly float[] pose = new float[9];

        KoruModelView(IntPtr model, string name, Transform parent, Material material)
        {
            Root = new GameObject(name);
            Root.transform.SetParent(parent, false);
            Body = new GameObject("Body").transform;
            Body.SetParent(Root.transform, false);
            var info = new float[6];
            uint count = KoruNative.koru_view_part_count(model);
            for (uint i = 0; i < count; i++)
            {
                uint v = KoruNative.koru_view_part_vertex_count(model, i);
                uint n = KoruNative.koru_view_part_index_count(model, i);
                var positions = new float[v * 3];
                var normals = new float[v * 3];
                var colors = new float[v * 4];
                var indices = new uint[n];
                KoruNative.koru_view_part_copy(model, i, positions, normals, colors, indices);
                KoruNative.koru_view_part_info(model, i, info);
                var p = new Vector3[v];
                var nn = new Vector3[v];
                var c = new Color[v];
                for (int k = 0; k < v; k++)
                {
                    p[k] = new Vector3(positions[k * 3], positions[k * 3 + 1], positions[k * 3 + 2]);
                    nn[k] = new Vector3(normals[k * 3], normals[k * 3 + 1], normals[k * 3 + 2]);
                    c[k] = new Color(colors[k * 4], colors[k * 4 + 1], colors[k * 4 + 2], colors[k * 4 + 3]);
                }
                var tris = new int[n];
                for (int k = 0; k < n; k++) tris[k] = (int)indices[k];
                var mesh = new Mesh { indexFormat = v > 65000 ? IndexFormat.UInt32 : IndexFormat.UInt16 };
                mesh.vertices = p;
                mesh.normals = nn;
                mesh.colors = c;
                mesh.triangles = tris;
                mesh.RecalculateBounds();
                var part = new GameObject("Part " + i);
                part.transform.SetParent(Body, false);
                var pivot = new Vector3(info[0], info[1], info[2]);
                part.transform.localPosition = pivot;
                part.AddComponent<MeshFilter>().sharedMesh = mesh;
                var renderer = part.AddComponent<MeshRenderer>();
                renderer.sharedMaterial = material;
                renderer.shadowCastingMode = ShadowCastingMode.Off;
                renderer.receiveShadows = false;
                parts.Add(part.transform);
                pivots.Add(pivot);
                anims.Add(new Vector3(info[3], info[4], info[5]));
            }
            var environment = new float[27];
            if (KoruNative.koru_view_environment(model, environment)) Environment = environment;
            KoruNative.koru_view_free(model);
        }

        static KoruModelView Make(IntPtr model, string name, Transform parent, Material material)
        {
            return model == IntPtr.Zero ? null : new KoruModelView(model, name, parent, material);
        }

        public static KoruModelView Place(string place, Transform parent, Material material)
        {
            return Make(KoruNative.koru_view_place(KoruNative.Utf8(place)), "Place " + place, parent, material);
        }

        public static KoruModelView Creature(string species, int stage, Transform parent, Material material)
        {
            return Make(KoruNative.koru_view_creature(KoruNative.Utf8(species), (byte)stage), species, parent, material);
        }

        public static KoruModelView Particle(string name, Transform parent, Material material)
        {
            return Make(KoruNative.koru_view_particle(KoruNative.Utf8(name)), name, parent, material);
        }

        /// Moves every part as the Rust animations say. `calm` keeps decorations still.
        public void Animate(float time, bool calm)
        {
            for (int i = 0; i < parts.Count; i++)
            {
                if (anims[i].x == 0) continue;
                Pose(parts[i], pivots[i], (uint)anims[i].x, anims[i].y, anims[i].z, time, calm);
            }
        }

        /// Places a transform at the pose of an animation, around `rest`.
        public static void Pose(Transform t, Vector3 rest, uint anim, float phase, float amount, float time, bool calm)
        {
            KoruNative.koru_view_pose(anim, phase, amount, time, calm, pose);
            t.localPosition = rest + new Vector3(pose[0], pose[1], pose[2]);
            t.localRotation = Quaternion.Euler(pose[3], pose[4], pose[5]);
            t.localScale = new Vector3(pose[6], pose[7], pose[8]);
        }

        public void Destroy()
        {
            foreach (var t in parts)
            {
                var filter = t.GetComponent<MeshFilter>();
                if (filter != null) UnityEngine.Object.Destroy(filter.sharedMesh);
            }
            UnityEngine.Object.Destroy(Root);
        }
    }
}
