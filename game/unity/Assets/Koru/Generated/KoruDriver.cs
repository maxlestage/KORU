// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;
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
            if (text != null && Mathf.Approximately(unit, u)) return;
            unit = u;
            var light = new Color(0.95f, 0.97f, 0.94f);
            text = new GUIStyle(GUI.skin.label) { fontSize = Mathf.RoundToInt(u * 0.5f), wordWrap = true };
            text.normal.textColor = light;
            small = new GUIStyle(text) { fontSize = Mathf.RoundToInt(u * 0.42f) };
            small.normal.textColor = new Color(0.74f, 0.82f, 0.78f);
            title = new GUIStyle(text) { fontSize = Mathf.RoundToInt(u * 0.62f), fontStyle = FontStyle.Bold };
            panel = new GUIStyle { border = new RectOffset(32, 32, 32, 32) };
            panel.normal.background = Image("panel", 96);
            button = Sliced("button", "button_pressed", light, Mathf.RoundToInt(u * 0.5f));
            main = Sliced("button_main", "button_pressed", new Color(0.02f, 0.14f, 0.1f), Mathf.RoundToInt(u * 0.52f));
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

        void ToggleHand()
        {
            var s = state.settings;
            string hand = s.hand == "Left" ? "Right" : "Left";
            Play("{\"type\":\"settings\",\"settings\":{\"hand\":\"" + hand + "\",\"text_speed\":\"" + s.text_speed
                + "\",\"target_scale\":" + s.target_scale + ",\"haptics\":" + (s.haptics ? "true" : "false")
                + ",\"reduce_motion\":" + (s.reduce_motion ? "true" : "false") + ",\"high_contrast\":" + (s.high_contrast ? "true" : "false")
                + ",\"gentle\":" + (s.gentle ? "true" : "false") + "}}");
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
                    GUI.Label(new Rect(r.x + pad * 1.5f, r.y + pad * 0.7f + i * u * 0.75f, r.width - pad * 3, u * 0.8f), log[i], i == log.Count - 1 ? text : small);
            }

            // Bottom: the buttons on the side of the hand that plays, the team on the other.
            var actions = state.actions ?? new KoruActionDto[0];
            float bw = Mathf.Min(safe.width * 0.6f, u * 9.5f);
            float bh = u * 1.5f;
            float bx = left ? safe.x + pad : safe.xMax - pad - bw;
            float by = safe.yMax - pad - bh;
            int shown = 0;
            for (int i = actions.Length - 1; i >= 0 && shown < 6; i--, shown++)
            {
                if (GUI.Button(new Rect(bx, by, bw, bh), Plain(actions[i].label), i == 0 ? main : button))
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

        void OnDestroy()
        {
            if (client != null) client.Dispose();
            foreach (var tex in images.Values) Destroy(tex);
        }
    }
}
