//! The Unity project of KORU, written from Rust.
//!
//! Unity can only call a native library from C# (`[DllImport]`), and needs a script to
//! draw and to build. Those files are generated here, so every line of the project is
//! still authored in Rust, and none of them holds a rule of the game:
//!
//! - `KoruNative.cs`: the seven C functions of `koru.h`, nothing else;
//! - `KoruClient.cs`: the same, as a C# object that frees what it holds;
//! - `KoruDto.cs`: the shape of the JSON the game sends (for `JsonUtility`);
//! - `KoruDriver.cs`: draws what the game says (texts, bars, the buttons it offers, on the
//!   side of the hand that plays), sends back the command of the tapped button, saves;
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

const NATIVE: &str = r#"using System;
using System.Runtime.InteropServices;
using System.Text;

namespace Koru
{
    /// The C functions of the game logic (koru.h). A binding only.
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
"#;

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

const DTO: &str = r#"using System;

namespace Koru
{
    // The shape of the JSON sent by the game (koru-ffi), for JsonUtility.

    [Serializable] public class KoruCreatureDto { public string key; public string name; public int stage; public int level; public int hp; public int max_hp; public int bond; public bool can_evolve; }
    [Serializable] public class KoruWildDto { public string key; public string name; public int level; public int hp; public int max_hp; public int trust; public bool resting; }
    [Serializable] public class KoruActionDto { public string label; public string command_json; }
    [Serializable] public class KoruQuestDto { public string title; public string goal; }
    [Serializable] public class KoruItemDto { public string name; public int count; }
    [Serializable] public class KoruSettingsDto { public string hand; public string text_speed; public int target_scale; public bool haptics; public bool reduce_motion; public bool high_contrast; public bool gentle; }
    [Serializable] public class KoruStateDto { public string place; public string place_name; public string zone_name; public bool in_battle; public KoruCreatureDto[] team; public KoruWildDto battle; public KoruItemDto[] inventory; public KoruQuestDto quest; public KoruSettingsDto settings; public KoruActionDto[] actions; }
    [Serializable] public class KoruEventDto { public string kind; public string text; }
    [Serializable] public class KoruResultDto { public bool ok; public string error; public KoruEventDto[] events; public KoruStateDto state; }
}
"#;

const DRIVER: &str = r#"using System;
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
"#;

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

const INTEROP: &str = r#"using System;
using Koru;

// Plays through the real Rust library from .NET, as Unity will: run by the CI with
// LD_LIBRARY_PATH pointing at game/target/release (libkoru.so).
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
            string go = "{\"type\":\"go\",\"to\":\"Meadow\"}";
            string result = game.Apply(go);
            if (!result.Contains("\"ok\":true") || !result.Contains("La prairie")) return Fail("apply: " + result);
            if (!game.Apply("{\"type\":\"fight\",\"slot\":0}").Contains("\"ok\":false")) return Fail("a fight outside a battle was accepted");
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
        Console.WriteLine("KORU interop: ok (Rust ⇄ C#)");
        return 0;
    }
}
"#;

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
