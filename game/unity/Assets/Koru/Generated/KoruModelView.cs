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

        /// Builds a model and frees it. Each part gets the material of its style, decided by
        /// Rust (`creature`: creatures and animals; `far`: the sky, behind everything).
        KoruModelView(IntPtr model, string name, Transform parent, bool creature, bool far)
        {
            Root = new GameObject(name);
            Root.transform.SetParent(parent, false);
            Body = new GameObject("Body").transform;
            Body.SetParent(Root.transform, false);
            var info = new float[6];
            // The props in full up close, their lighter copy far away.
            var always = new List<Renderer>();
            var nearOnly = new List<Renderer>();
            var farOnly = new List<Renderer>();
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
                // Textured parts (the characters): their coordinates, from the bottom here.
                int texture = KoruNative.koru_view_part_texture(model, i);
                if (texture >= 0)
                {
                    var uvs = new float[v * 2];
                    if (KoruNative.koru_view_part_uvs(model, i, uvs))
                    {
                        var uv = new Vector2[v];
                        for (int k = 0; k < v; k++) uv[k] = new Vector2(uvs[k * 2], 1f - uvs[k * 2 + 1]);
                        mesh.uv = uv;
                    }
                }
                mesh.triangles = tris;
                mesh.RecalculateBounds();
                var part = new GameObject("Part " + i);
                part.transform.SetParent(Body, false);
                var pivot = new Vector3(info[0], info[1], info[2]);
                part.transform.localPosition = pivot;
                part.AddComponent<MeshFilter>().sharedMesh = mesh;
                var renderer = part.AddComponent<MeshRenderer>();
                renderer.sharedMaterial = KoruMaterials.Get(model, i, creature, far, texture);
                renderer.shadowCastingMode = ShadowCastingMode.Off;
                renderer.receiveShadows = false;
                byte lod = KoruNative.koru_view_part_lod(model, i);
                (lod == 1 ? nearOnly : lod == 2 ? farOnly : always).Add(renderer);
                parts.Add(part.transform);
                pivots.Add(pivot);
                anims.Add(new Vector3(info[3], info[4], info[5]));
            }
            if (nearOnly.Count > 0 || farOnly.Count > 0)
            {
                nearOnly.AddRange(always);
                farOnly.AddRange(always);
                var group = Root.AddComponent<LODGroup>();
                group.SetLODs(new[] { new LOD(0.55f, nearOnly.ToArray()), new LOD(0f, farOnly.ToArray()) });
                group.RecalculateBounds();
            }
            var environment = new float[27];
            if (KoruNative.koru_view_environment(model, environment)) Environment = environment;
            KoruNative.koru_view_free(model);
        }

        /// A model handed by the library (null stays null); it is freed once built.
        public static KoruModelView FromHandle(IntPtr model, string name, Transform parent, bool creature, bool far)
        {
            return model == IntPtr.Zero ? null : new KoruModelView(model, name, parent, creature, far);
        }

        /// A model by the key the director gives ("creature:fernu:1", "life:rabbit"…).
        public static KoruModelView Model(string key, Transform parent, bool creature, bool far)
        {
            return FromHandle(KoruNative.koru_view_model(KoruNative.Utf8(key)), key, parent, creature, far);
        }

        public static KoruModelView Place(string place, Transform parent)
        {
            return FromHandle(KoruNative.koru_view_place(KoruNative.Utf8(place)), "Place " + place, parent, false, false);
        }

        public static KoruModelView Creature(string species, int stage, Transform parent)
        {
            return FromHandle(KoruNative.koru_view_creature(KoruNative.Utf8(species), (byte)stage), species, parent, true, false);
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

        /// The same, for a burst of particles: every part at the burst's `phase` (a negative
        /// phase: an ordinary model).
        public void Animate(float time, bool calm, float phase)
        {
            if (phase < 0f)
            {
                Animate(time, calm);
                return;
            }
            for (int i = 0; i < parts.Count; i++)
            {
                if (anims[i].x == 0) continue;
                Pose(parts[i], pivots[i], (uint)anims[i].x, phase, anims[i].z, time, false);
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

    /// One material per style (gloss, fog, outline, near fade, pattern), shared by every
    /// part that has it. The style of each part comes from Rust.
    public static class KoruMaterials
    {
        static Shader shader;
        static readonly Dictionary<string, Material> cache = new Dictionary<string, Material>();
        static readonly float[] style = new float[5];

        static readonly Dictionary<int, Texture2D> textures = new Dictionary<int, Texture2D>();

        /// A texture of the library (a JPEG picture), decoded once.
        static Texture2D LoadTexture(int index)
        {
            Texture2D t;
            if (textures.TryGetValue(index, out t)) return t;
            uint size = KoruNative.koru_view_texture_size((uint)index);
            var bytes = new byte[size];
            t = new Texture2D(2, 2, TextureFormat.RGBA32, true);
            if (size > 0 && KoruNative.koru_view_texture_copy((uint)index, bytes)) t.LoadImage(bytes);
            t.wrapMode = TextureWrapMode.Repeat;
            t.filterMode = FilterMode.Trilinear;
            textures[index] = t;
            return t;
        }

        public static Material Get(IntPtr model, uint part, bool creature, bool far, int texture)
        {
            if (!KoruNative.koru_view_part_style(model, part, creature, style))
            {
                style[0] = 0f; style[1] = 1f; style[2] = 0f; style[3] = 0f; style[4] = 0f;
            }
            if (far)
            {
                style[1] = 0f;
                style[2] = 0f;
            }
            string key = style[0] + "|" + style[1] + "|" + style[2] + "|" + style[3] + "|" + style[4] + "|" + far + "|" + texture;
            Material material;
            if (cache.TryGetValue(key, out material)) return material;
            if (shader == null) shader = Shader.Find("Koru/Toon");
            material = new Material(shader != null ? shader : Shader.Find("Unlit/Color"));
            material.SetFloat("_Gloss", style[0]);
            material.SetFloat("_Fog", style[1]);
            material.SetFloat("_Outline", style[2]);
            material.SetFloat("_Near", style[3]);
            material.SetFloat("_Detail", style[4]);
            if (texture >= 0) material.mainTexture = LoadTexture(texture);
            if (far)
            {
                // The sky: drawn first, without depth, so that everything stands before it.
                material.SetFloat("_ZWrite", 0f);
                material.renderQueue = 1000;
            }
            cache[key] = material;
            return material;
        }
    }
}
