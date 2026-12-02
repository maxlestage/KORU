//! The Unity project of KORU, written from Rust.
//!
//! Unity can only call a native library from C# (`[DllImport]`), and needs a script to
//! draw and to build. Those files are generated here, so every line of the project is
//! still authored in Rust, and none of them holds a rule of the game:
//!
//! - `KoruNative.cs`: the seven C functions of `koru.h`, nothing else;
//! - `KoruClient.cs`: the same, as a C# object that frees what it holds;
//! - `KoruDto.cs`: the shape of the JSON the game sends (for `JsonUtility`);
//! - `KoruModelView.cs`: builds the meshes Rust makes (koru-view) and poses their parts
//!   every frame with the animations Rust computes;
//! - `KoruScene.cs`: the 3D scene: the place, the creatures where the staging puts them,
//!   the camera, the light, the fog and the effects of each tap;
//! - `KoruDriver.cs`: the 2D interface, drawn with the images Rust makes (panels, buttons,
//!   gauges, portraits): the quest, the story, the team, and the buttons the game offers on
//!   the side of the hand that plays; it sends back the tapped command and saves;
//! - `Resources/KoruToon.shader`: the toon shading (the same formulas as the previews);
//! - `Editor/KoruBuild.cs`: the Android (IL2CPP, ARM64 + ARMv7) and iOS builds;
//! - the scene, the build settings and the Unity version;
//! - `Tests/Interop`: a .NET console program that plays through the real library.
//!
//! `cargo run -p koru-ffi --bin koru-unity` writes them into `game/unity`; a test checks
//! they are up to date.

/// The Unity version of the project (Unity 6.3 LTS).
pub const UNITY_VERSION: &str = "6000.3.29f1";

const SCENE_GUID: &str = "8f2c1d4b6a7e4c0f9b3d5e7a1c2b4d6e";

const HEADER: &str = "// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.\n// Do not edit: change the Rust generator. No rule of the game lives here.\n";

const NATIVE: &str = r##"using System;
using System.Runtime.InteropServices;
using System.Text;

namespace Koru
{
    /// The C functions of the game logic and its presentation (koru.h). A binding only.
    public static class KoruNative
    {
#if UNITY_IOS && !UNITY_EDITOR
        const string Lib = "__Internal";
#else
        const string Lib = "koru";
#endif

        [DllImport(Lib)] public static extern IntPtr koru_game_new(ulong seed, byte[] save, byte[] lang);
        [DllImport(Lib)] public static extern IntPtr koru_game_apply(IntPtr game, byte[] command);
        [DllImport(Lib)] public static extern IntPtr koru_game_state(IntPtr game);
        [DllImport(Lib)] public static extern IntPtr koru_game_save(IntPtr game);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_game_set_lang(IntPtr game, byte[] lang);
        [DllImport(Lib)] public static extern void koru_game_free(IntPtr game);
        [DllImport(Lib)] public static extern void koru_string_free(IntPtr s);
        [DllImport(Lib)] public static extern IntPtr koru_game_stage(IntPtr game);

        [DllImport(Lib)] public static extern IntPtr koru_view_place(byte[] place);
        [DllImport(Lib)] public static extern IntPtr koru_view_creature(byte[] species, byte stage);
        [DllImport(Lib)] public static extern IntPtr koru_view_particle(byte[] name);
        [DllImport(Lib)] public static extern uint koru_view_part_count(IntPtr model);
        [DllImport(Lib)] public static extern uint koru_view_part_vertex_count(IntPtr model, uint part);
        [DllImport(Lib)] public static extern uint koru_view_part_index_count(IntPtr model, uint part);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_view_part_info(IntPtr model, uint part, [Out] float[] info);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_view_part_copy(IntPtr model, uint part, [Out] float[] positions, [Out] float[] normals, [Out] float[] colors, [Out] uint[] indices);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_view_environment(IntPtr model, [Out] float[] environment);
        [DllImport(Lib)] public static extern void koru_view_free(IntPtr model);
        [DllImport(Lib)] public static extern void koru_view_pose(uint anim, float phase, float amount, float time, [MarshalAs(UnmanagedType.I1)] bool calm, [Out] float[] pose);
        [DllImport(Lib)] public static extern IntPtr koru_view_image(byte[] name, uint size);
        [DllImport(Lib)] public static extern uint koru_view_image_size(IntPtr image);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_view_image_copy(IntPtr image, [Out] byte[] rgba);
        [DllImport(Lib)] public static extern void koru_view_image_free(IntPtr image);

        /// A NUL-terminated UTF-8 string, or null.
        public static byte[] Utf8(string s)
        {
            return s == null ? null : Encoding.UTF8.GetBytes(s + "\0");
        }

        /// Reads a string returned by the library, then gives it back.
        public static string Take(IntPtr p)
        {
            if (p == IntPtr.Zero) return null;
            try { return Marshal.PtrToStringUTF8(p); }
            finally { koru_string_free(p); }
        }
    }
}
"##;

const CLIENT: &str = r#"using System;

namespace Koru
{
    /// A game in progress, held by the Rust library. Everything is JSON.
    public sealed class KoruClient : IDisposable
    {
        IntPtr game;

        public KoruClient(ulong seed, string save, string language)
        {
            game = KoruNative.koru_game_new(seed, KoruNative.Utf8(string.IsNullOrEmpty(save) ? null : save), KoruNative.Utf8(language));
            if (game == IntPtr.Zero) throw new InvalidOperationException("unreadable save");
        }

        /// Plays a command (the `command_json` of an action of the state).
        public string Apply(string commandJson) { return KoruNative.Take(KoruNative.koru_game_apply(game, KoruNative.Utf8(commandJson))); }
        public string State() { return KoruNative.Take(KoruNative.koru_game_state(game)); }
        public string Save() { return KoruNative.Take(KoruNative.koru_game_save(game)); }
        /// The staging of the 3D scene now (JSON).
        public string Stage() { return KoruNative.Take(KoruNative.koru_game_stage(game)); }
        public bool SetLanguage(string code) { return KoruNative.koru_game_set_lang(game, KoruNative.Utf8(code)); }

        public void Dispose()
        {
            if (game != IntPtr.Zero)
            {
                KoruNative.koru_game_free(game);
                game = IntPtr.Zero;
            }
            GC.SuppressFinalize(this);
        }

        ~KoruClient() { Dispose(); }
    }
}
"#;

const DTO: &str = r##"using System;

namespace Koru
{
    // The shape of the JSON sent by the game and its presentation (koru-ffi), for JsonUtility.

    [Serializable] public class KoruCreatureDto { public string key; public string name; public string element; public int stage; public int level; public int hp; public int max_hp; public int bond; public bool can_evolve; public KoruActionDto[] actions; }
    [Serializable] public class KoruBeastDto { public string key; public string name; public string element; public string story; public bool seen; public bool befriended; public int owned; public int stage; }
    [Serializable] public class KoruChoiceDto { public string label; public bool selected; public string command_json; }
    [Serializable] public class KoruSettingRowDto { public string key; public string name; public string help; public KoruChoiceDto[] choices; }
    [Serializable] public class KoruLabelsDto { public string creatures; public string team; public string refuge; public string bestiary; public string close; public string seen; public string friend; public string with_you; public string refuge_empty; public string settings; public string scan_choose; }
    [Serializable] public class KoruWildDto { public string key; public string name; public int level; public int hp; public int max_hp; public int trust; public bool resting; }
    [Serializable] public class KoruActionDto { public string label; public string command_json; }
    [Serializable] public class KoruQuestDto { public string title; public string goal; }
    [Serializable] public class KoruItemDto { public string name; public int count; }
    [Serializable] public class KoruSettingsDto { public string hand; public string text_speed; public int target_scale; public bool haptics; public bool reduce_motion; public bool high_contrast; public bool gentle; public bool scan; public int scan_ms; }
    [Serializable] public class KoruStateDto { public string place; public string place_name; public string zone_name; public bool in_battle; public KoruCreatureDto[] team; public KoruCreatureDto[] refuge; public int team_size; public KoruBeastDto[] bestiary; public KoruLabelsDto labels; public KoruSettingRowDto[] settings_screen; public int text_delay_ms; public KoruWildDto battle; public KoruItemDto[] inventory; public KoruQuestDto quest; public KoruSettingsDto settings; public KoruActionDto[] actions; }
    [Serializable] public class KoruEventDto { public string kind; public string text; }
    [Serializable] public class KoruEffectDto { public string target; public int anim; public string particles; public int count; public float delay; public float duration; public bool haptic; }
    [Serializable] public class KoruResultDto { public bool ok; public string error; public KoruEventDto[] events; public KoruEffectDto[] effects; public KoruStateDto state; }
    [Serializable] public class KoruActorDto { public string role; public string species; public int stage; public float[] position; public float yaw; public float scale; public bool resting; }
    [Serializable] public class KoruCameraDto { public float[] position; public float[] target; public float fov; }
    [Serializable] public class KoruStageDto { public string place; public bool battle; public KoruActorDto[] actors; public KoruCameraDto camera; }
}
"##;

const DRIVER: &str = r##"using System;
using System.Collections.Generic;
using System.IO;
using System.Text;
using UnityEngine;

namespace Koru
{
    /// Starts KORU with any scene: the game (Rust), the 3D scene (KoruScene) and the 2D
    /// interface drawn with the images Rust makes. Every control sits on the side of the
    /// hand that plays; nothing here decides a rule of the game.
    public sealed class KoruDriver : MonoBehaviour
    {
        KoruClient client;
        KoruStateDto state;
        KoruScene scene;
        readonly List<string> log = new List<string>();
        readonly Dictionary<string, Texture2D> images = new Dictionary<string, Texture2D>();
        string savePath;
        GUIStyle text, small, title, button, main, panel;
        float unit;
        bool roster;
        bool settingsOpen;
        Vector2 rosterScroll;
        Vector2 settingsScroll;
        bool contrast;
        float lineStart;
        float scanStart;

        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.AfterSceneLoad)]
        static void Boot()
        {
            if (FindAnyObjectByType<KoruDriver>() != null) return;
            var host = new GameObject("KORU");
            DontDestroyOnLoad(host);
            host.AddComponent<KoruDriver>();
        }

        void Awake()
        {
            Application.targetFrameRate = 60;
            var camera = Camera.main;
            if (camera == null)
            {
                camera = new GameObject("Camera").AddComponent<Camera>();
                camera.tag = "MainCamera";
                DontDestroyOnLoad(camera.gameObject);
            }
            camera.nearClipPlane = 0.1f;
            camera.farClipPlane = 200f;
            var world = new GameObject("World");
            DontDestroyOnLoad(world);
            scene = world.AddComponent<KoruScene>();
            scene.Init(camera);

            savePath = Path.Combine(Application.persistentDataPath, "koru-save.json");
            string save = File.Exists(savePath) ? File.ReadAllText(savePath) : null;
            ulong seed = (ulong)DateTime.UtcNow.Ticks;
            try { client = new KoruClient(seed, save, Language()); }
            catch (InvalidOperationException) { client = new KoruClient(seed, null, Language()); }
            Refresh(JsonUtility.FromJson<KoruStateDto>(client.State()));
        }

        static string Language()
        {
            switch (Application.systemLanguage)
            {
                case SystemLanguage.French: return "fr";
                case SystemLanguage.Spanish: return "es";
                default: return "en";
            }
        }

        void Refresh(KoruStateDto now)
        {
            state = now;
            scene.Calm = state.settings != null && state.settings.reduce_motion;
            scene.Haptics = state.settings == null || state.settings.haptics;
            scene.Show(JsonUtility.FromJson<KoruStageDto>(client.Stage()));
        }

        void Play(string commandJson)
        {
            var result = JsonUtility.FromJson<KoruResultDto>(client.Apply(commandJson));
            if (!result.ok) { Debug.LogWarning("KORU: " + result.error); return; }
            Refresh(result.state);
            scene.Play(result.effects);
            foreach (var e in result.events) log.Add(Plain(e.text));
            lineStart = Time.time;
            scanStart = Time.time;
            while (log.Count > 3) log.RemoveAt(0);
            File.WriteAllText(savePath, client.Save());
        }

        /// The texts without the pictograms the default font cannot draw.
        static string Plain(string s)
        {
            if (string.IsNullOrEmpty(s)) return s;
            var b = new StringBuilder(s.Length);
            foreach (char c in s)
            {
                if (char.IsSurrogate(c) || (c >= 0x2600 && c <= 0x27BF) || (c >= 0x2B00 && c <= 0x2BFF) || c == 0xFE0F || c == 0x200D) continue;
                b.Append(c);
            }
            return b.ToString().Trim();
        }

        Texture2D Image(string name, int size)
        {
            Texture2D tex;
            if (images.TryGetValue(name, out tex)) return tex;
            var handle = KoruNative.koru_view_image(KoruNative.Utf8(name), (uint)size);
            if (handle == IntPtr.Zero) return null;
            int s = (int)KoruNative.koru_view_image_size(handle);
            var rgba = new byte[s * s * 4];
            KoruNative.koru_view_image_copy(handle, rgba);
            KoruNative.koru_view_image_free(handle);
            tex = new Texture2D(s, s, TextureFormat.RGBA32, false) { filterMode = FilterMode.Bilinear, wrapMode = TextureWrapMode.Clamp };
            tex.LoadRawTextureData(rgba);
            tex.Apply();
            images[name] = tex;
            return tex;
        }

        GUIStyle Sliced(string normal, string active, Color color, int fontSize)
        {
            var style = new GUIStyle(GUI.skin.button) { fontSize = fontSize, wordWrap = true, alignment = TextAnchor.MiddleLeft, padding = new RectOffset((int)(unit * 0.6f), (int)(unit * 0.4f), 4, 4) };
            style.border = new RectOffset(32, 32, 32, 32);
            style.normal.background = Image(normal, 96);
            style.hover.background = Image(normal, 96);
            style.active.background = Image(active, 96);
            style.normal.textColor = style.hover.textColor = style.active.textColor = color;
            return style;
        }

        void Styles(float u)
        {
            bool wantContrast = state.settings != null && state.settings.high_contrast;
            if (text != null && Mathf.Approximately(unit, u) && contrast == wantContrast) return;
            unit = u;
            contrast = wantContrast;
            var light = new Color(0.95f, 0.97f, 0.94f);
            text = new GUIStyle(GUI.skin.label) { fontSize = Mathf.RoundToInt(u * 0.5f), wordWrap = true };
            text.normal.textColor = light;
            small = new GUIStyle(text) { fontSize = Mathf.RoundToInt(u * 0.42f) };
            small.normal.textColor = new Color(0.74f, 0.82f, 0.78f);
            title = new GUIStyle(text) { fontSize = Mathf.RoundToInt(u * 0.62f), fontStyle = FontStyle.Bold };
            panel = new GUIStyle { border = new RectOffset(32, 32, 32, 32) };
            panel.normal.background = Image(contrast ? "panel_contrast" : "panel", 96);
            button = Sliced(contrast ? "button_contrast" : "button", "button_pressed", contrast ? Color.white : light, Mathf.RoundToInt(u * 0.5f));
            main = Sliced(contrast ? "button_main_contrast" : "button_main", "button_pressed", contrast ? Color.black : new Color(0.02f, 0.14f, 0.1f), Mathf.RoundToInt(u * 0.52f));
            if (contrast) small.normal.textColor = Color.white;
            main.fontStyle = FontStyle.Bold;
        }

        void Bar(Rect r, float value, float max, string fill)
        {
            GUI.DrawTexture(r, Image("bar_track", 96), ScaleMode.StretchToFill);
            float k = max > 0 ? Mathf.Clamp01(value / max) : 0f;
            if (k > 0f) GUI.DrawTexture(new Rect(r.x, r.y, Mathf.Max(r.width * k, r.height), r.height), Image(fill, 96), ScaleMode.StretchToFill);
        }

        void Portrait(Rect r, string key, int stage)
        {
            var tex = Image("portrait:" + key + ":" + stage, 128);
            if (tex != null) GUI.DrawTexture(r, tex, ScaleMode.ScaleToFit);
        }

        /// The other hand: the choice the game offers in its settings, not one built here.
        void ToggleHand()
        {
            foreach (var row in state.settings_screen ?? new KoruSettingRowDto[0])
            {
                if (row.key != "hand") continue;
                foreach (var choice in row.choices ?? new KoruChoiceDto[0])
                {
                    if (!choice.selected) { Play(choice.command_json); return; }
                }
            }
        }

        /// While scanning, the button lit now.
        int Lit(int count)
        {
            if (state.settings == null || !state.settings.scan || count == 0) return -1;
            float ms = Mathf.Max(600, state.settings.scan_ms);
            return Mathf.FloorToInt((Time.time - scanStart) * 1000f / ms) % count;
        }

        void OnGUI()
        {
            if (state == null) return;
            Rect safe = Screen.safeArea;
            safe.y = Screen.height - safe.yMax;
            float scale = state.settings != null && state.settings.target_scale > 0 ? state.settings.target_scale / 125f : 1f;
            float u = Mathf.Min(safe.width, safe.height) / 15f * scale;
            Styles(u);
            float pad = u * 0.35f;
            bool left = state.settings != null && state.settings.hand == "Left";
            var labels = state.labels ?? new KoruLabelsDto();
            if (roster)
            {
                Roster(safe, u, pad, left, labels);
                return;
            }
            if (settingsOpen)
            {
                SettingsScreen(safe, u, pad, left, labels);
                return;
            }

            // Top: the quest, and the hand switch on the side of the other hand.
            var top = new Rect(safe.x + pad, safe.y + pad, safe.width - pad * 3 - u * 1.8f, u * 2.1f);
            if (left) top.x = safe.x + pad * 2 + u * 1.8f;
            GUI.Box(top, GUIContent.none, panel);
            GUI.DrawTexture(new Rect(top.x + pad, top.y + pad, u * 1.3f, u * 1.3f), Image("logo", 96), ScaleMode.ScaleToFit);
            if (state.quest != null && !string.IsNullOrEmpty(state.quest.title))
            {
                GUI.Label(new Rect(top.x + u * 1.9f, top.y + pad * 0.6f, top.width - u * 2.2f, u * 0.8f), state.quest.title, title);
                GUI.Label(new Rect(top.x + u * 1.9f, top.y + u * 0.85f, top.width - u * 2.2f, u * 1.2f), state.quest.goal, small);
            }
            var handRect = new Rect(left ? safe.x + pad : safe.xMax - pad - u * 1.8f, safe.y + pad, u * 1.8f, u * 2.1f);
            if (GUI.Button(handRect, left ? "◀" : "▶", button)) ToggleHand();
            var rosterRect = new Rect(handRect.x, handRect.yMax + pad * 0.5f, handRect.width, u * 1.3f);
            if (GUI.Button(rosterRect, (state.team != null ? state.team.Length : 0) + "/" + state.team_size, button)) roster = true;
            var settingsRect = new Rect(handRect.x, rosterRect.yMax + pad * 0.5f, handRect.width, u * 1.3f);
            if (GUI.Button(settingsRect, "Aa", button)) settingsOpen = true;

            float y = top.yMax + pad;
            GUI.Label(new Rect(safe.x + pad * 2, y, safe.width - pad * 4, u * 0.8f), state.zone_name + " · " + state.place_name, small);
            y += u * 0.8f;

            // The wild creature of a battle, under the quest.
            if (state.in_battle && state.battle != null && !string.IsNullOrEmpty(state.battle.key))
            {
                var b = state.battle;
                var r = new Rect(safe.xMax - pad - u * 7.2f, y, u * 7.2f, u * 2.4f);
                GUI.Box(r, GUIContent.none, panel);
                Portrait(new Rect(r.x + pad, r.y + pad, u * 1.6f, u * 1.6f), b.key, 0);
                GUI.Label(new Rect(r.x + u * 2.1f, r.y + pad * 0.5f, r.width - u * 2.4f, u * 0.8f), b.name + "  " + b.level, title);
                Bar(new Rect(r.x + u * 2.1f, r.y + u * 1.0f, r.width - u * 2.5f, u * 0.4f), b.hp, b.max_hp, "bar_energy");
                Bar(new Rect(r.x + u * 2.1f, r.y + u * 1.6f, r.width - u * 2.5f, u * 0.4f), b.trust, 100, "bar_trust");
                y = r.yMax + pad;
            }

            // The last lines of the story.
            if (log.Count > 0)
            {
                var r = new Rect(safe.x + pad, y, safe.width - pad * 2, u * (0.75f * log.Count + 0.5f));
                GUI.Box(r, GUIContent.none, panel);
                for (int i = 0; i < log.Count; i++)
                {
                    string line = log[i];
                    // The last line appears at the speed the player chose.
                    if (i == log.Count - 1 && state.text_delay_ms > 0)
                    {
                        int shown = Mathf.FloorToInt((Time.time - lineStart) * 1000f / state.text_delay_ms);
                        if (shown < line.Length) line = line.Substring(0, Mathf.Max(0, shown));
                    }
                    GUI.Label(new Rect(r.x + pad * 1.5f, r.y + pad * 0.7f + i * u * 0.75f, r.width - pad * 3, u * 0.8f), line, i == log.Count - 1 ? text : small);
                }
            }

            // Bottom: the buttons on the side of the hand that plays, the team on the other.
            var actions = state.actions ?? new KoruActionDto[0];
            float bw = Mathf.Min(safe.width * 0.6f, u * 9.5f);
            float bh = u * 1.5f;
            float bx = left ? safe.x + pad : safe.xMax - pad - bw;
            float by = safe.yMax - pad - bh;
            int lit = Lit(Mathf.Min(actions.Length, 6));
            if (lit >= 0)
            {
                // Scanning: one big button along the bottom chooses the lit one.
                var choose = new Rect(safe.x + pad, safe.yMax - pad - u * 2.4f, safe.width - pad * 2, u * 2.4f);
                if (GUI.Button(choose, labels.scan_choose, main))
                {
                    Play(actions[lit].command_json);
                    return;
                }
                by = choose.y - pad - bh;
            }
            for (int i = Mathf.Min(actions.Length, 6) - 1; i >= 0; i--)
            {
                var style = lit >= 0 ? (i == lit ? main : button) : (i == 0 ? main : button);
                if (GUI.Button(new Rect(bx, by, bw, bh), Plain(actions[i].label), style))
                {
                    Play(actions[i].command_json);
                    break;
                }
                by -= bh + pad * 0.5f;
            }
            float tw = safe.width - bw - pad * 3;
            float tx = left ? bx + bw + pad : safe.x + pad;
            float ty = safe.yMax - pad;
            var team = state.team ?? new KoruCreatureDto[0];
            for (int i = 0; i < team.Length; i++)
            {
                var c = team[i];
                ty -= u * 1.7f;
                var r = new Rect(tx, ty, tw, u * 1.55f);
                GUI.Box(r, GUIContent.none, panel);
                Portrait(new Rect(r.x + pad * 0.5f, r.y + pad * 0.4f, u * 1.2f, u * 1.2f), c.key, c.stage);
                GUI.Label(new Rect(r.x + u * 1.45f, r.y + pad * 0.3f, r.width - u * 1.6f, u * 0.7f), c.name + " " + c.level + (c.can_evolve ? " +" : ""), small);
                Bar(new Rect(r.x + u * 1.45f, r.y + u * 0.8f, r.width - u * 1.7f, u * 0.28f), c.hp, c.max_hp, "bar_energy");
                Bar(new Rect(r.x + u * 1.45f, r.y + u * 1.15f, r.width - u * 1.7f, u * 0.2f), c.bond, 100, "bar_bond");
                if (state.in_battle) break;
            }
        }

        /// The creatures: the team in order (with the buttons to move them), the refuge and
        /// the bestiary. Every button comes from the game.
        void Roster(Rect safe, float u, float pad, bool left, KoruLabelsDto labels)
        {
            var area = new Rect(safe.x + pad, safe.y + pad, safe.width - pad * 2, safe.height - pad * 2);
            GUI.Box(area, GUIContent.none, panel);
            float bw = Mathf.Min(area.width * 0.4f, u * 5f);
            var close = new Rect(left ? area.x + pad : area.xMax - pad - bw, area.y + pad, bw, u * 1.4f);
            if (GUI.Button(close, labels.close ?? "×", main)) { roster = false; return; }
            GUI.Label(new Rect(left ? close.xMax + pad : area.x + pad * 2, area.y + pad, area.width - bw - pad * 4, u * 1.4f), labels.creatures + " · " + (state.team != null ? state.team.Length : 0) + "/" + state.team_size, title);

            var team = state.team ?? new KoruCreatureDto[0];
            var refuge = state.refuge ?? new KoruCreatureDto[0];
            var beasts = state.bestiary ?? new KoruBeastDto[0];
            float row = u * 2.9f;
            float height = u * 1.2f + team.Length * row + u * 1.2f + Mathf.Max(1, refuge.Length) * row + u * 1.2f + beasts.Length * u * 2.6f;
            var view = new Rect(area.x + pad, close.yMax + pad, area.width - pad * 2, area.yMax - close.yMax - pad * 2);
            float w = view.width - u * 0.6f;
            rosterScroll = GUI.BeginScrollView(view, rosterScroll, new Rect(0, 0, w, height));
            float y = 0f;
            GUI.Label(new Rect(0, y, w, u), labels.team, title);
            y += u * 1.2f;
            for (int i = 0; i < team.Length; i++)
            {
                if (Creature(team[i], i + 1, new Rect(0, y, w, row - pad * 0.5f), u, pad, left)) { GUI.EndScrollView(); return; }
                y += row;
            }
            GUI.Label(new Rect(0, y, w, u), labels.refuge + " (" + refuge.Length + ")", title);
            y += u * 1.2f;
            if (refuge.Length == 0) { GUI.Label(new Rect(0, y, w, u), labels.refuge_empty, small); y += row; }
            for (int i = 0; i < refuge.Length; i++)
            {
                if (Creature(refuge[i], 0, new Rect(0, y, w, row - pad * 0.5f), u, pad, left)) { GUI.EndScrollView(); return; }
                y += row;
            }
            int friends = 0;
            foreach (var b in beasts) if (b.befriended) friends++;
            GUI.Label(new Rect(0, y, w, u), labels.bestiary + " (" + friends + "/" + beasts.Length + ")", title);
            y += u * 1.2f;
            foreach (var b in beasts)
            {
                var r = new Rect(0, y, w, u * 2.4f);
                GUI.Box(r, GUIContent.none, panel);
                if (b.seen) Portrait(new Rect(r.x + pad, r.y + pad, u * 1.8f, u * 1.8f), b.key, b.stage);
                else GUI.Label(new Rect(r.x + pad, r.y + pad, u * 1.8f, u * 1.8f), "?", title);
                string badge = b.befriended ? labels.friend : (b.seen ? labels.seen : "");
                if (b.owned > 0) badge += " · " + b.owned + " " + labels.with_you;
                GUI.Label(new Rect(r.x + u * 2.3f, r.y + pad * 0.5f, r.width - u * 2.5f, u * 0.8f), b.name + (b.seen ? "  ·  " + b.element : ""), text);
                GUI.Label(new Rect(r.x + u * 2.3f, r.y + u * 0.8f, r.width - u * 2.5f, u * 1.5f), (badge.Length > 0 ? badge + " — " : "") + b.story, small);
                y += u * 2.6f;
            }
            GUI.EndScrollView();
        }

        /// The accessibility settings: every choice comes from the game, the current one
        /// is the main button.
        void SettingsScreen(Rect safe, float u, float pad, bool left, KoruLabelsDto labels)
        {
            var area = new Rect(safe.x + pad, safe.y + pad, safe.width - pad * 2, safe.height - pad * 2);
            GUI.Box(area, GUIContent.none, panel);
            float bw = Mathf.Min(area.width * 0.4f, u * 5f);
            var close = new Rect(left ? area.x + pad : area.xMax - pad - bw, area.y + pad, bw, u * 1.4f);
            if (GUI.Button(close, labels.close ?? "×", main)) { settingsOpen = false; return; }
            GUI.Label(new Rect(left ? close.xMax + pad : area.x + pad * 2, area.y + pad, area.width - bw - pad * 4, u * 1.4f), labels.settings, title);
            var rows = state.settings_screen ?? new KoruSettingRowDto[0];
            var view = new Rect(area.x + pad, close.yMax + pad, area.width - pad * 2, area.yMax - close.yMax - pad * 2);
            float w = view.width - u * 0.6f;
            float rowHeight = u * 4.1f;
            settingsScroll = GUI.BeginScrollView(view, settingsScroll, new Rect(0, 0, w, rows.Length * rowHeight));
            float y = 0f;
            foreach (var row in rows)
            {
                GUI.Label(new Rect(0, y, w, u * 0.8f), row.name, text);
                GUI.Label(new Rect(0, y + u * 0.75f, w, u * 0.8f), row.help, small);
                var choices = row.choices ?? new KoruChoiceDto[0];
                float cw = Mathf.Min(u * 3.4f, (w - pad * (choices.Length - 1)) / Mathf.Max(1, choices.Length));
                float cx = left ? 0f : w - cw;
                for (int i = 0; i < choices.Length; i++)
                {
                    int k = left ? i : choices.Length - 1 - i;
                    if (GUI.Button(new Rect(cx, y + u * 1.7f, cw, u * 1.6f), choices[k].label, choices[k].selected ? main : button))
                    {
                        Play(choices[k].command_json);
                        GUI.EndScrollView();
                        return;
                    }
                    cx += left ? cw + pad : -(cw + pad);
                }
                y += rowHeight;
            }
            GUI.EndScrollView();
        }

        /// A creature of the list; true when one of its buttons was tapped.
        bool Creature(KoruCreatureDto c, int position, Rect r, float u, float pad, bool left)
        {
            GUI.Box(r, GUIContent.none, panel);
            Portrait(new Rect(r.x + pad, r.y + pad, u * 1.5f, u * 1.5f), c.key, c.stage);
            string head = (position > 0 ? position + ". " : "") + c.name + "  " + c.level + "  ·  " + c.element;
            GUI.Label(new Rect(r.x + u * 2f, r.y + pad * 0.5f, r.width - u * 2.2f, u * 0.8f), head, text);
            Bar(new Rect(r.x + u * 2f, r.y + u * 0.95f, r.width - u * 2.4f, u * 0.28f), c.hp, c.max_hp, "bar_energy");
            Bar(new Rect(r.x + u * 2f, r.y + u * 1.3f, r.width - u * 2.4f, u * 0.2f), c.bond, 100, "bar_bond");
            var actions = c.actions ?? new KoruActionDto[0];
            float bw = u * 3.2f;
            float bx = left ? r.x + pad : r.xMax - pad - bw;
            for (int i = 0; i < actions.Length; i++)
            {
                var label = actions[i].label;
                int cut = label.IndexOf(" · ");
                if (cut > 0) label = label.Substring(0, cut);
                if (GUI.Button(new Rect(bx, r.y + u * 1.65f, bw, u * 1.05f), label, button))
                {
                    Play(actions[i].command_json);
                    return true;
                }
                bx += left ? bw + pad * 0.4f : -(bw + pad * 0.4f);
            }
            return false;
        }

        void OnDestroy()
        {
            if (client != null) client.Dispose();
            foreach (var tex in images.Values) Destroy(tex);
        }
    }
}
"##;

const MODEL: &str = r##"using System;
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
"##;

const SCENE: &str = r##"using System.Collections.Generic;
using UnityEngine;

namespace Koru
{
    /// The 3D scene: the place, the creatures where the staging puts them, the camera,
    /// the light and the effects of each tap. Everything comes from Rust (koru-view).
    public sealed class KoruScene : MonoBehaviour
    {
        sealed class Actor
        {
            public KoruActorDto Dto;
            public KoruModelView View;
            public float EffectStart = -100f;
            public uint EffectAnim;
        }

        sealed class Particle
        {
            public KoruModelView View;
            public float Start;
        }

        sealed class Pending
        {
            public float At;
            public KoruEffectDto Effect;
        }

        Material material;
        Material creatureMaterial;
        Camera view;
        Light sun;
        KoruModelView place;
        string placeName;
        readonly Dictionary<string, Actor> actors = new Dictionary<string, Actor>();
        readonly List<Particle> particles = new List<Particle>();
        readonly List<Pending> pending = new List<Pending>();
        Vector3 cameraPosition = new Vector3(0f, 1.6f, -3.9f);
        Vector3 cameraTarget = new Vector3(0f, 0.55f, 1.4f);
        float cameraFov = 50f;

        /// Decorative motions stay still (the player's "reduce motion" setting).
        public bool Calm;
        /// Vibrations (the player's "haptics" setting).
        public bool Haptics = true;

        public void Init(Camera camera)
        {
            view = camera;
            var shader = Shader.Find("Koru/Toon");
            material = new Material(shader != null ? shader : Shader.Find("Unlit/Color"));
            // Creatures shine a little and get an outline (a place shares one material with
            // its sky, so it keeps none).
            creatureMaterial = new Material(material);
            creatureMaterial.SetFloat("_Gloss", 1f);
            creatureMaterial.SetFloat("_Outline", 0.022f);
            var light = new GameObject("Sun");
            light.transform.SetParent(transform, false);
            sun = light.AddComponent<Light>();
            sun.type = LightType.Directional;
            sun.shadows = LightShadows.None;
            view.transform.position = cameraPosition;
            view.transform.LookAt(cameraTarget);
        }

        static Vector3 V(float[] a)
        {
            return a != null && a.Length >= 3 ? new Vector3(a[0], a[1], a[2]) : Vector3.zero;
        }

        static Color C(float[] e, int i)
        {
            return new Color(e[i], e[i + 1], e[i + 2], 1f);
        }

        void Environment(float[] e)
        {
            if (e == null) return;
            view.clearFlags = CameraClearFlags.SolidColor;
            view.backgroundColor = C(e, 3);
            // The fog is the shader's own, as in WebGL and the previews.
            RenderSettings.fog = false;
            Shader.SetGlobalColor("_KoruFog", C(e, 6));
            Shader.SetGlobalVector("_KoruFogRange", new Vector4(e[9], e[10], 0f, 0f));
            var direction = new Vector3(e[11], e[12], e[13]);
            sun.transform.rotation = Quaternion.LookRotation(direction);
            sun.color = C(e, 14);
            RenderSettings.ambientMode = UnityEngine.Rendering.AmbientMode.Flat;
            RenderSettings.ambientLight = C(e, 17);
            Shader.SetGlobalVector("_KoruSunDir", direction.normalized);
            Shader.SetGlobalColor("_KoruSun", C(e, 14));
            // Light from the sky above and from the ground below.
            var ambient = C(e, 17);
            var top = C(e, 0);
            Shader.SetGlobalColor("_KoruSky", new Color((ambient.r + top.r) * 0.55f, (ambient.g + top.g) * 0.55f, (ambient.b + top.b) * 0.55f));
            Shader.SetGlobalColor("_KoruGround", new Color(ambient.r * 0.5f + 0.06f, ambient.g * 0.55f + 0.08f, ambient.b * 0.4f + 0.03f));
        }

        /// Shows the staging of the game (koru_game_stage).
        public void Show(KoruStageDto stage)
        {
            if (stage == null) return;
            if (stage.place != placeName)
            {
                if (place != null) place.Destroy();
                place = KoruModelView.Place(stage.place, transform, material);
                placeName = stage.place;
                if (place != null) Environment(place.Environment);
            }
            var seen = new HashSet<string>();
            var actorsNow = stage.actors ?? new KoruActorDto[0];
            for (int i = 0; i < actorsNow.Length; i++)
            {
                var a = actorsNow[i];
                string key = a.role == "wild" ? "wild" : "team" + i;
                seen.Add(key);
                Actor actor;
                if (!actors.TryGetValue(key, out actor) || actor.Dto.species != a.species || actor.Dto.stage != a.stage)
                {
                    if (actor != null) actor.View.Destroy();
                    actor = new Actor { View = KoruModelView.Creature(a.species, a.stage, transform, creatureMaterial) };
                    if (actor.View == null) continue;
                    actor.View.Root.transform.localPosition = V(a.position);
                    actors[key] = actor;
                }
                actor.Dto = a;
            }
            var gone = new List<string>();
            foreach (var pair in actors) if (!seen.Contains(pair.Key)) gone.Add(pair.Key);
            foreach (var key in gone)
            {
                actors[key].View.Destroy();
                actors.Remove(key);
            }
            if (stage.camera != null)
            {
                cameraPosition = V(stage.camera.position);
                cameraTarget = V(stage.camera.target);
                cameraFov = stage.camera.fov;
            }
        }

        /// Plays the effects of a tap, each at its time.
        public void Play(KoruEffectDto[] effects)
        {
            if (effects == null) return;
            foreach (var e in effects) pending.Add(new Pending { At = Time.time + e.delay, Effect = e });
        }

        IEnumerable<Actor> Targets(string target)
        {
            foreach (var pair in actors)
            {
                var role = pair.Value.Dto.role;
                if (target == "team" ? role != "wild" : role == target) yield return pair.Value;
            }
        }

        void Fire(KoruEffectDto e)
        {
            foreach (var actor in Targets(e.target))
            {
                if (e.anim > 0)
                {
                    actor.EffectAnim = (uint)e.anim;
                    actor.EffectStart = Time.time;
                }
                if (!string.IsNullOrEmpty(e.particles))
                {
                    for (int i = 0; i < e.count; i++)
                    {
                        var p = KoruModelView.Particle(e.particles, transform, material);
                        if (p == null) break;
                        var spread = Random.insideUnitCircle * 0.35f;
                        p.Root.transform.localPosition = actor.View.Root.transform.localPosition + new Vector3(spread.x, 0.7f + Random.value * 0.3f, spread.y - 0.2f);
                        particles.Add(new Particle { View = p, Start = Time.time + i * 0.08f });
                    }
                }
            }
#if UNITY_ANDROID || UNITY_IOS
            if (e.haptic && Haptics) Handheld.Vibrate();
#endif
        }

        void Update()
        {
            float t = Time.time;
            float k = 1f - Mathf.Exp(-4f * Time.deltaTime);
            for (int i = pending.Count - 1; i >= 0; i--)
            {
                if (pending[i].At <= t)
                {
                    Fire(pending[i].Effect);
                    pending.RemoveAt(i);
                }
            }
            // The grass sways in the wind, unless motions are reduced.
            Shader.SetGlobalFloat("_KoruWind", Calm ? 0f : 1f);
            if (place != null) place.Animate(t, Calm);
            foreach (var actor in actors.Values)
            {
                var root = actor.View.Root.transform;
                root.localPosition = Vector3.Lerp(root.localPosition, V(actor.Dto.position), k);
                var roll = actor.Dto.resting ? 12f : 0f;
                root.localRotation = Quaternion.Slerp(root.localRotation, Quaternion.Euler(0f, actor.Dto.yaw, roll), k);
                root.localScale = Vector3.one * (actor.Dto.scale > 0 ? actor.Dto.scale : 1f);
                actor.View.Animate(t, Calm || actor.Dto.resting);
                float age = t - actor.EffectStart;
                if (age >= 0f && age < 1.2f) KoruModelView.Pose(actor.View.Body, Vector3.zero, actor.EffectAnim, 0f, 1f, age, false);
                else KoruModelView.Pose(actor.View.Body, Vector3.zero, 0, 0f, 1f, 0f, false);
            }
            for (int i = particles.Count - 1; i >= 0; i--)
            {
                float age = t - particles[i].Start;
                particles[i].View.Root.SetActive(age >= 0f);
                particles[i].View.Animate(Mathf.Max(age, 0f), false);
                if (age > 1.3f)
                {
                    particles[i].View.Destroy();
                    particles.RemoveAt(i);
                }
            }
            view.transform.position = Vector3.Lerp(view.transform.position, cameraPosition, k);
            var look = Quaternion.LookRotation(cameraTarget - view.transform.position);
            view.transform.rotation = Quaternion.Slerp(view.transform.rotation, look, k * 1.5f);
            view.fieldOfView = Mathf.Lerp(view.fieldOfView, cameraFov, k);
        }
    }
}
"##;

const SHADER: &str = r##"// The shading of KORU, the same as the WebGL renderer and the previews: linear colours,
// light from the sky and the ground, a soft toon sun, a glossy highlight (_Gloss), a rim
// light, glowing colours (vertex alpha 0), the fog of the place, a filmic tone curve, and
// a dark outline (_Outline, in metres) drawn from the back of a slightly bigger hull, and
// grass swaying in the wind (_KoruWind).
Shader "Koru/Toon"
{
    Properties
    {
        _Gloss ("Gloss", Float) = 0
        _Outline ("Outline", Float) = 0
    }
    SubShader
    {
        Tags { "RenderType" = "Opaque" "Queue" = "Geometry" }

        CGINCLUDE
        #include "UnityCG.cginc"
        float4 _KoruSunDir;
        float4 _KoruSun;
        float4 _KoruSky;
        float4 _KoruGround;
        float4 _KoruFog;
        float4 _KoruFogRange;
        float _Gloss;
        float _Outline;
        float _KoruWind;

        struct appdata
        {
            float4 vertex : POSITION;
            float3 normal : NORMAL;
            float4 color : COLOR;
        };

        struct v2f
        {
            float4 pos : SV_POSITION;
            float3 normal : TEXCOORD0;
            float3 world : TEXCOORD1;
            float4 color : COLOR;
        };

        float3 Lin(float3 c)
        {
            #ifdef UNITY_COLORSPACE_GAMMA
            return GammaToLinearSpace(c);
            #else
            return c;
            #endif
        }

        float3 Finish(float3 rgb, float3 world)
        {
            float d = distance(_WorldSpaceCameraPos, world);
            float fog = saturate((d - _KoruFogRange.x) / max(_KoruFogRange.y - _KoruFogRange.x, 0.01));
            rgb = lerp(rgb, Lin(_KoruFog.rgb), fog);
            rgb = saturate((rgb * (2.51 * rgb + 0.03)) / (rgb * (2.43 * rgb + 0.59) + 0.14));
            float luma = dot(rgb, float3(0.299, 0.587, 0.114));
            rgb = saturate(lerp(luma.xxx, rgb, 1.2));
            #ifdef UNITY_COLORSPACE_GAMMA
            rgb = LinearToGammaSpace(rgb);
            #endif
            return rgb;
        }
        ENDCG

        // The outline: the back of a hull a little bigger than the shape.
        Pass
        {
            Cull Front
            CGPROGRAM
            #pragma vertex vert
            #pragma fragment frag

            v2f vert(appdata v)
            {
                v2f o;
                float3 n = UnityObjectToWorldNormal(v.normal);
                float3 w = mul(unity_ObjectToWorld, v.vertex).xyz + n * _Outline;
                o.pos = UnityWorldToClipPos(w);
                o.normal = n;
                o.world = w;
                o.color = v.color;
                return o;
            }

            fixed4 frag(v2f i) : SV_Target
            {
                clip(_Outline - 0.0001);
                float3 base = GammaToLinearSpace(i.color.rgb);
                return fixed4(Finish(base * 0.12 + float3(0.008, 0.012, 0.02), i.world), 1);
            }
            ENDCG
        }

        Pass
        {
            Cull Off
            CGPROGRAM
            #pragma vertex vert
            #pragma fragment frag

            v2f vert(appdata v)
            {
                v2f o;
                float3 w = mul(unity_ObjectToWorld, v.vertex).xyz;
                // Grass: the tips (alpha just under 1) sway in gusts of wind.
                float sway = saturate((1 - v.color.a) * 100) * step(0.98, v.color.a) * _KoruWind;
                float t = _Time.y;
                float gust = sin(t * 1.7 + w.x * 0.45 + w.z * 0.3) * 0.5 + 0.5;
                w.x += sway * (sin(t * 2.3 + w.x * 1.3 + w.z * 0.7) * 0.05 + gust * 0.08);
                w.z += sway * cos(t * 1.9 + w.z * 1.1) * 0.04;
                o.pos = UnityWorldToClipPos(w);
                o.normal = UnityObjectToWorldNormal(v.normal);
                o.world = w;
                o.color = v.color;
                return o;
            }

            fixed4 frag(v2f i) : SV_Target
            {
                float3 n = normalize(i.normal);
                float3 v = normalize(_WorldSpaceCameraPos - i.world);
                if (dot(n, v) < 0) n = -n;
                // Vertex colours are sRGB in every colour space.
                float3 base = GammaToLinearSpace(i.color.rgb);
                float3 l = -_KoruSunDir.xyz;
                float ndl = dot(n, l);
                float diff = smoothstep(-0.2, 0.25, ndl) * 0.72 + smoothstep(0.45, 0.7, ndl) * 0.28;
                float3 hemi = lerp(Lin(_KoruGround.rgb), Lin(_KoruSky.rgb), n.y * 0.5 + 0.5);
                float3 h = normalize(l + v);
                float spec = smoothstep(0.55, 0.7, pow(max(dot(n, h), 0), 32)) * _Gloss;
                float rim = pow(1 - max(dot(n, v), 0), 3);
                float3 sun = Lin(_KoruSun.rgb);
                float3 lit = base * (hemi * 0.42 + sun * diff * 1.3) + sun * spec * 0.55 + (sun * diff + hemi) * rim * 0.22;
                float3 rgb = lerp(base * 1.15, lit, i.color.a > 0.98 ? 1 : i.color.a);
                return fixed4(Finish(rgb, i.world), 1);
            }
            ENDCG
        }
    }
}
"##;

const BUILD: &str = r#"using System;
using System.Linq;
using UnityEditor;
using UnityEditor.Build;

namespace Koru.Editor
{
    /// The builds, from the command line (CI): Android (IL2CPP, ARM64 + ARMv7, APK) and
    /// iOS (an Xcode project, signed afterwards). The native library comes from Rust:
    /// Assets/Plugins/Android/libs/<abi>/libkoru.so and Assets/Plugins/iOS/libkoru.a.
    public static class KoruBuild
    {
        static string Arg(string name, string fallback)
        {
            var args = Environment.GetCommandLineArgs();
            int i = Array.IndexOf(args, name);
            return i >= 0 && i + 1 < args.Length ? args[i + 1] : fallback;
        }

        static string[] Scenes()
        {
            return EditorBuildSettings.scenes.Where(s => s.enabled).Select(s => s.path).ToArray();
        }

        static void Common()
        {
            PlayerSettings.companyName = "KORU";
            PlayerSettings.productName = "KORU";
            PlayerSettings.bundleVersion = Arg("-buildVersion", "0.1.0");
        }

        public static void BuildAndroid()
        {
            Common();
            PlayerSettings.SetApplicationIdentifier(NamedBuildTarget.Android, "com.koru.game");
            PlayerSettings.SetScriptingBackend(NamedBuildTarget.Android, ScriptingImplementation.IL2CPP);
            PlayerSettings.Android.targetArchitectures = AndroidArchitecture.ARM64 | AndroidArchitecture.ARMv7;
            EditorUserBuildSettings.buildAppBundle = false;
            Build(BuildTarget.Android, Arg("-customBuildPath", "Builds/Android/KORU.apk"));
        }

        public static void BuildiOS()
        {
            Common();
            PlayerSettings.SetApplicationIdentifier(NamedBuildTarget.iOS, "com.koru.game");
            Build(BuildTarget.iOS, Arg("-customBuildPath", "Builds/iOS"));
        }

        static void Build(BuildTarget target, string path)
        {
            var report = BuildPipeline.BuildPlayer(new BuildPlayerOptions
            {
                scenes = Scenes(),
                locationPathName = path,
                target = target,
                options = BuildOptions.None,
            });
            if (report.summary.result != UnityEditor.Build.Reporting.BuildResult.Succeeded)
                EditorApplication.Exit(1);
        }
    }
}
"#;

const INTEROP: &str = r##"using System;
using System.Runtime.InteropServices;
using Koru;

// Plays through the real Rust library from .NET, as Unity will: the game, then the
// presentation (models, poses, staging, images). Run by the CI with LD_LIBRARY_PATH
// pointing at game/target/release (libkoru.so).
static class Program
{
    static int Fail(string message)
    {
        Console.Error.WriteLine("FAILED: " + message);
        return 1;
    }

    static int Main()
    {
        using (var game = new KoruClient(7, null, "fr"))
        {
            string state = game.State();
            if (!state.Contains("\"place_name\":\"Le campement\"")) return Fail("state: " + state);
            string result = game.Apply("{\"type\":\"go\",\"to\":\"Meadow\"}");
            if (!result.Contains("\"ok\":true") || !result.Contains("La prairie") || !result.Contains("\"effects\"")) return Fail("apply: " + result);
            if (!game.Apply("{\"type\":\"fight\",\"slot\":0}").Contains("\"ok\":false")) return Fail("a fight outside a battle was accepted");
            if (!game.Stage().Contains("\"place\":\"Meadow\"")) return Fail("stage: " + game.Stage());
            string save = game.Save();
            using (var again = new KoruClient(0, save, "es"))
            {
                if (!again.State().Contains("La pradera")) return Fail("reloaded: " + again.State());
                if (!again.SetLanguage("en") || again.SetLanguage("de")) return Fail("languages");
            }
        }
        try
        {
            new KoruClient(0, "{oops", "fr");
            return Fail("a broken save was accepted");
        }
        catch (InvalidOperationException) { }

        // The presentation: a place with its environment, a creature, a pose, an image.
        IntPtr place = KoruNative.koru_view_place(KoruNative.Utf8("Lake"));
        if (place == IntPtr.Zero) return Fail("no lake");
        uint parts = KoruNative.koru_view_part_count(place);
        uint vertices = 0;
        for (uint i = 0; i < parts; i++)
        {
            uint v = KoruNative.koru_view_part_vertex_count(place, i);
            uint n = KoruNative.koru_view_part_index_count(place, i);
            var p = new float[v * 3];
            var nn = new float[v * 3];
            var c = new float[v * 4];
            var idx = new uint[n];
            if (!KoruNative.koru_view_part_copy(place, i, p, nn, c, idx)) return Fail("copy " + i);
            foreach (var k in idx) if (k >= v) return Fail("index out of range");
            vertices += v;
        }
        var env = new float[27];
        if (!KoruNative.koru_view_environment(place, env) || env[26] <= 0) return Fail("environment");
        KoruNative.koru_view_free(place);

        IntPtr fernu = KoruNative.koru_view_creature(KoruNative.Utf8("fernu"), 2);
        var info = new float[6];
        if (fernu == IntPtr.Zero || !KoruNative.koru_view_part_info(fernu, 0, info)) return Fail("fernu");
        KoruNative.koru_view_free(fernu);

        var pose = new float[9];
        KoruNative.koru_view_pose(11, 0f, 1f, 0.25f, false, pose);
        if (pose[1] <= 0f) return Fail("a hop goes up");

        IntPtr image = KoruNative.koru_view_image(KoruNative.Utf8("portrait:plumo:1"), 64);
        var rgba = new byte[64 * 64 * 4];
        if (image == IntPtr.Zero || KoruNative.koru_view_image_size(image) != 64 || !KoruNative.koru_view_image_copy(image, rgba)) return Fail("image");
        KoruNative.koru_view_image_free(image);

        Console.WriteLine("KORU interop: ok (Rust ⇄ C#), " + parts + " parts and " + vertices + " vertices at the lake");
        return 0;
    }
}
"##;

const CSPROJ: &str = r#"<Project Sdk="Microsoft.NET.Sdk">
  <!-- GENERATED from Rust (game/ffi/src/unity.rs). Checks the C# binding against the real library. -->
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <Nullable>disable</Nullable>
    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include="Program.cs" />
    <Compile Include="../../Assets/Koru/Generated/KoruNative.cs" />
    <Compile Include="../../Assets/Koru/Generated/KoruClient.cs" />
  </ItemGroup>
</Project>
"#;

/// Every file of the Unity project, relative to `game/unity`.
pub fn files() -> Vec<(&'static str, String)> {
    let cs = |body: &str| format!("{HEADER}{body}");
    vec![
        ("Assets/Koru/Generated/KoruNative.cs", cs(NATIVE)),
        ("Assets/Koru/Generated/KoruClient.cs", cs(CLIENT)),
        ("Assets/Koru/Generated/KoruDto.cs", cs(DTO)),
        ("Assets/Koru/Generated/KoruDriver.cs", cs(DRIVER)),
        ("Assets/Koru/Generated/KoruModelView.cs", cs(MODEL)),
        ("Assets/Koru/Generated/KoruScene.cs", cs(SCENE)),
        ("Assets/Koru/Resources/KoruToon.shader", format!("{HEADER}{SHADER}")),
        ("Assets/Koru/Editor/KoruBuild.cs", cs(BUILD)),
        (
            "Assets/Koru/Main.unity",
            "%YAML 1.1\n%TAG !u! tag:unity3d.com,2011:\n".to_owned(),
        ),
        (
            "Assets/Koru/Main.unity.meta",
            format!("fileFormatVersion: 2\nguid: {SCENE_GUID}\nDefaultImporter:\n  externalObjects: {{}}\n  userData: \n  assetBundleName: \n  assetBundleVariant: \n"),
        ),
        (
            "ProjectSettings/EditorBuildSettings.asset",
            format!("%YAML 1.1\n%TAG !u! tag:unity3d.com,2011:\n--- !u!1045 &1\nEditorBuildSettings:\n  m_ObjectHideFlags: 0\n  serializedVersion: 2\n  m_Scenes:\n  - enabled: 1\n    path: Assets/Koru/Main.unity\n    guid: {SCENE_GUID}\n  m_configObjects: {{}}\n"),
        ),
        (
            "ProjectSettings/ProjectVersion.txt",
            format!("m_EditorVersion: {UNITY_VERSION}\n"),
        ),
        (
            "Packages/manifest.json",
            "{\n  \"dependencies\": {\n    \"com.unity.modules.imgui\": \"1.0.0\",\n    \"com.unity.modules.jsonserialize\": \"1.0.0\",\n    \"com.unity.modules.ui\": \"1.0.0\",\n    \"com.unity.modules.vibration\": \"1.0.0\"\n  }\n}\n".to_owned(),
        ),
        (
            ".gitignore",
            "/Library/\n/Temp/\n/Obj/\n/Logs/\n/Builds/\n/UserSettings/\n/Assets/Plugins/\n/Assets/Plugins.meta\n/Tests/Interop/bin/\n/Tests/Interop/obj/\n".to_owned(),
        ),
        ("Tests/Interop/Program.cs", cs(INTEROP)),
        ("Tests/Interop/Interop.csproj", CSPROJ.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The files in game/unity are the ones this module writes.
    #[test]
    fn the_unity_project_is_up_to_date() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../unity");
        for (path, content) in files() {
            let on_disk = std::fs::read_to_string(root.join(path)).unwrap_or_default();
            assert!(
                on_disk == content,
                "game/unity/{path} is out of date: run `cargo run -p koru-ffi --bin koru-unity`"
            );
        }
    }

    #[test]
    fn the_binding_declares_every_function_of_the_header() {
        for line in crate::HEADER
            .lines()
            .filter(|l| l.contains("koru_") && l.contains('('))
        {
            let name = line
                .split('(')
                .next()
                .unwrap()
                .rsplit([' ', '*'])
                .next()
                .unwrap();
            assert!(NATIVE.contains(&format!(" {name}(")), "{name}");
        }
    }
}
