// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;
using System.Collections.Generic;
using System.IO;
using UnityEngine;

namespace Koru
{
    /// Draws what the game says and sends back the button the player taps. It starts by
    /// itself with any scene. The 3D and 2D presentation will replace this screen; the
    /// game logic stays in Rust.
    public sealed class KoruDriver : MonoBehaviour
    {
        KoruClient client;
        KoruStateDto state;
        readonly List<string> log = new List<string>();
        string savePath;
        GUIStyle text, title, button, main;

        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.AfterSceneLoad)]
        static void Boot()
        {
            if (FindAnyObjectByType<KoruDriver>() != null) return;
            var camera = new GameObject("Camera").AddComponent<Camera>();
            camera.clearFlags = CameraClearFlags.SolidColor;
            camera.backgroundColor = new Color(0.024f, 0.098f, 0.102f);
            DontDestroyOnLoad(camera.gameObject);
            var host = new GameObject("KORU");
            DontDestroyOnLoad(host);
            host.AddComponent<KoruDriver>();
        }

        void Awake()
        {
            Application.targetFrameRate = 60;
            savePath = Path.Combine(Application.persistentDataPath, "koru-save.json");
            string save = File.Exists(savePath) ? File.ReadAllText(savePath) : null;
            ulong seed = (ulong)DateTime.UtcNow.Ticks;
            try { client = new KoruClient(seed, save, Language()); }
            catch (InvalidOperationException) { client = new KoruClient(seed, null, Language()); }
            state = JsonUtility.FromJson<KoruStateDto>(client.State());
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

        void Play(string commandJson)
        {
            var result = JsonUtility.FromJson<KoruResultDto>(client.Apply(commandJson));
            if (!result.ok) { Debug.LogWarning("KORU: " + result.error); return; }
            state = result.state;
            foreach (var e in result.events)
            {
                log.Add(e.text);
                Feel(e.kind);
            }
            while (log.Count > 5) log.RemoveAt(0);
            File.WriteAllText(savePath, client.Save());
        }

        /// Multisensory feedback, when the player wants it.
        void Feel(string kind)
        {
            if (state.settings == null || !state.settings.haptics) return;
#if UNITY_ANDROID || UNITY_IOS
            if (kind == "befriended" || kind == "evolved" || kind == "quest_completed" || kind == "moved")
                Handheld.Vibrate();
#endif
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

        void Styles(float u)
        {
            text = new GUIStyle(GUI.skin.label) { fontSize = Mathf.RoundToInt(u * 0.55f), wordWrap = true };
            text.normal.textColor = new Color(0.95f, 0.97f, 0.94f);
            title = new GUIStyle(text) { fontSize = Mathf.RoundToInt(u * 0.85f), fontStyle = FontStyle.Bold };
            button = new GUIStyle(GUI.skin.button) { fontSize = Mathf.RoundToInt(u * 0.55f), wordWrap = true };
            main = new GUIStyle(button) { fontStyle = FontStyle.Bold };
            main.normal.textColor = new Color(0.43f, 0.88f, 0.6f);
        }

        void OnGUI()
        {
            if (state == null) return;
            Rect safe = Screen.safeArea;
            safe.y = Screen.height - safe.yMax;
            float scale = state.settings != null && state.settings.target_scale > 0 ? state.settings.target_scale / 125f : 1f;
            float u = Mathf.Min(safe.width, safe.height) / 16f * scale;
            Styles(u);
            float pad = u * 0.4f;
            float y = safe.y + pad;
            float w = safe.width - pad * 2;

            GUI.Label(new Rect(safe.x + pad, y, w, u), state.zone_name + " · " + state.place_name, title);
            y += u * 1.2f;
            if (state.quest != null && !string.IsNullOrEmpty(state.quest.title))
            {
                GUI.Label(new Rect(safe.x + pad, y, w, u * 1.6f), "📜 " + state.quest.title + " — " + state.quest.goal, text);
                y += u * 1.7f;
            }
            if (state.in_battle && state.battle != null)
            {
                var b = state.battle;
                GUI.Label(new Rect(safe.x + pad, y, w, u), b.name + "  " + b.hp + "/" + b.max_hp + "  ♥ " + b.trust + "/100", title);
                y += u * 1.1f;
            }
            foreach (var c in state.team ?? new KoruCreatureDto[0])
            {
                GUI.Label(new Rect(safe.x + pad, y, w, u * 0.8f), c.name + "  " + c.level + "  " + c.hp + "/" + c.max_hp + (c.can_evolve ? "  ✨" : ""), text);
                y += u * 0.8f;
            }
            y += pad;
            foreach (var line in log)
            {
                GUI.Label(new Rect(safe.x + pad, y, w, u * 1.5f), line, text);
                y += u * 0.9f;
            }

            // The buttons, from the bottom, on the side of the hand that plays.
            var actions = state.actions ?? new KoruActionDto[0];
            float bw = Mathf.Min(w, u * 11f);
            float bh = u * 1.6f;
            bool left = state.settings != null && state.settings.hand == "Left";
            float x = left ? safe.x + pad : safe.xMax - pad - bw;
            float by = safe.yMax - pad - bh;
            if (GUI.Button(new Rect(left ? safe.xMax - pad - u * 2.2f : safe.x + pad, safe.y + pad, u * 2.2f, u * 1.2f), left ? "◀✋" : "✋▶", button))
                ToggleHand();
            for (int i = actions.Length - 1; i >= 0; i--)
            {
                if (by < y) break;
                if (GUI.Button(new Rect(x, by, bw, bh), actions[i].label, i == 0 ? main : button))
                {
                    Play(actions[i].command_json);
                    break;
                }
                by -= bh + pad * 0.5f;
            }
        }

        void OnDestroy()
        {
            if (client != null) client.Dispose();
        }
    }
}
