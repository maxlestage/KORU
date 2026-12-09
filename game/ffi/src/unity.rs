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
//! - `Tests/UnityCheck`: compiles every Unity script against a copy of the Unity API it
//!   uses, so that the CI checks them without Unity.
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
        [DllImport(Lib)] public static extern int koru_view_part_texture(IntPtr model, uint part);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_view_part_uvs(IntPtr model, uint part, [Out] float[] uvs);
        [DllImport(Lib)] public static extern uint koru_view_texture_size(uint index);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_view_texture_copy(uint index, [Out] byte[] bytes);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_view_environment(IntPtr model, [Out] float[] environment);
        [DllImport(Lib)] public static extern void koru_view_free(IntPtr model);
        [DllImport(Lib)] public static extern void koru_view_pose(uint anim, float phase, float amount, float time, [MarshalAs(UnmanagedType.I1)] bool calm, [Out] float[] pose);
        [DllImport(Lib)] public static extern IntPtr koru_view_image(byte[] name, uint size);
        [DllImport(Lib)] public static extern IntPtr koru_game_map_image(IntPtr game, uint size, float turn, float radius);
        [DllImport(Lib)] public static extern uint koru_view_image_size(IntPtr image);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_view_image_copy(IntPtr image, [Out] byte[] rgba);
        [DllImport(Lib)] public static extern void koru_view_image_free(IntPtr image);

        [DllImport(Lib)] public static extern IntPtr koru_director_new();
        [DllImport(Lib)] public static extern void koru_director_free(IntPtr director);
        [DllImport(Lib)] public static extern void koru_director_show(IntPtr director, IntPtr game, double now);
        [DllImport(Lib)] public static extern void koru_director_step(IntPtr director, double now, float dt, float aspect);
        [DllImport(Lib)] public static extern void koru_director_camera(IntPtr director, [Out] float[] camera);
        [DllImport(Lib)] public static extern void koru_director_environment(IntPtr director, [Out] float[] environment);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_director_calm(IntPtr director);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_director_busy(IntPtr director);
        [DllImport(Lib)] public static extern uint koru_director_draw_count(IntPtr director);
        /// The key returned belongs to the director until its next step: read it, do not free it.
        [DllImport(Lib)] public static extern IntPtr koru_director_draw(IntPtr director, uint index, [Out] float[] draw);
        [DllImport(Lib)] public static extern IntPtr koru_director_grass(IntPtr director);
        [DllImport(Lib)] public static extern IntPtr koru_director_tap(IntPtr director, float x, float y, float width, float height);
        [DllImport(Lib)] public static extern void koru_director_orbit(IntPtr director, float degrees);
        [DllImport(Lib)] public static extern void koru_director_tilt(IntPtr director, float degrees);
        [DllImport(Lib)] public static extern byte koru_view_part_lod(IntPtr model, uint part);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_director_focus(IntPtr director, [Out] float[] focus);
        [DllImport(Lib)] public static extern void koru_director_zoom(IntPtr director, float factor);
        [DllImport(Lib)] public static extern IntPtr koru_director_steer(IntPtr director, float x, float y);
        [DllImport(Lib)] public static extern void koru_director_drive(IntPtr director, float x, float y);
        [DllImport(Lib)] public static extern IntPtr koru_director_settle(IntPtr director);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_director_head_for_map(IntPtr director, float u, float v, float turn, float radius);
        [DllImport(Lib)] public static extern void koru_director_stop_heading(IntPtr director);
        [DllImport(Lib)] public static extern void koru_director_head_for(IntPtr director, float east, float north);
        [DllImport(Lib)] public static extern IntPtr koru_game_map_places(IntPtr game, float radius);
        [DllImport(Lib)] public static extern int koru_view_bearing(float east, float north, float turn);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_director_guide(IntPtr director, [Out] float[] stick);
        [DllImport(Lib)] public static extern IntPtr koru_view_model(byte[] key);
        [DllImport(Lib)] public static extern IntPtr koru_view_open_world();
        [DllImport(Lib)] public static extern IntPtr koru_view_valley();
        [DllImport(Lib)] public static extern IntPtr koru_view_chunk(int x, int z);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_director_chunk_load(IntPtr director, [Out] int[] cell);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_director_chunk_drop(IntPtr director, [Out] int[] cell);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_view_part_style(IntPtr model, uint part, [MarshalAs(UnmanagedType.I1)] bool creature, [Out] float[] style);

        /// A NUL-terminated UTF-8 string, or null.
        public static byte[] Utf8(string s)
        {
            return s == null ? null : Encoding.UTF8.GetBytes(s + "\0");
        }

        /// Reads a string that still belongs to the library (not freed).
        public static string Peek(IntPtr p)
        {
            return p == IntPtr.Zero ? null : Marshal.PtrToStringUTF8(p);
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
using System.IO;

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
        /// The little map around the player, turned so that the camera looks up (an image
        /// to free with `koru_view_image_free`).
        /// The map around the player (radius in metres: 60 little, 160 big), as an image.
        public IntPtr MapImage(uint size, float turn, float radius) { return KoruNative.koru_game_map_image(game, size, turn, radius); }

        /// The nearest place of each kind on the map, to go there with one press (JSON:
        /// [{"label", "east", "north"}]).
        public string MapPlaces(float radius)
        {
            return KoruNative.Take(KoruNative.koru_game_map_places(game, radius));
        }
        public bool SetLanguage(string code) { return KoruNative.koru_game_set_lang(game, KoruNative.Utf8(code)); }
        /// The game itself, for the director of the 3D world (koru_director_show).
        public IntPtr Handle { get { return game; } }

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

    /// The save on the device: nothing is lost. A save this version cannot read (a newer
    /// game, a damaged file) is kept aside instead of being written over, and each save is
    /// written beside, then put in place at once: an app closed while it writes never
    /// leaves half a game.
    public static class KoruSaveFile
    {
        /// The game saved at `path`, or a new one (and the unreadable save kept aside).
        public static KoruClient Open(string path, ulong seed, string language)
        {
            string save = Read(path);
            try { return new KoruClient(seed, save, language); }
            catch (InvalidOperationException)
            {
                KeepAside(path, save);
                return new KoruClient(seed, null, language);
            }
        }

        /// The text saved at `path`, or the one written just before the app closed.
        public static string Read(string path)
        {
            if (File.Exists(path)) return File.ReadAllText(path);
            string next = path + ".next";
            return File.Exists(next) ? File.ReadAllText(next) : null;
        }

        /// Writes `text` at `path` in one go.
        public static void Write(string path, string text)
        {
            string next = path + ".next";
            File.WriteAllText(next, text);
            if (!File.Exists(path)) { File.Move(next, path); return; }
            try { File.Replace(next, path, null); }
            catch (PlatformNotSupportedException)
            {
                // Where a file cannot be replaced at once: copied over, then removed.
                File.Copy(next, path, true);
                File.Delete(next);
            }
        }

        /// Keeps an unreadable save beside, under a name of its own (« koru-save-kept-
        /// 20261209-102900.json »), and returns that path.
        public static string KeepAside(string path, string save)
        {
            if (string.IsNullOrEmpty(save)) return null;
            string dir = Path.GetDirectoryName(path);
            string kept = Path.Combine(dir ?? "", "koru-save-kept-" + DateTime.UtcNow.ToString("yyyyMMdd-HHmmss") + ".json");
            try { File.WriteAllText(kept, save); return kept; }
            catch (IOException) { return null; }
        }
    }
}
"#;

const DTO: &str = r##"using System;

namespace Koru
{
    // The shape of the JSON sent by the game and its presentation (koru-ffi), for JsonUtility.

    /// What a tap on the world means: commands (JSON strings) to try in order.
    [Serializable] public class KoruTapDto { public string[] list; }
    [Serializable] public class KoruPlaceDto { public string label; public float east; public float north; }
    [Serializable] public class KoruPlacesDto { public KoruPlaceDto[] list; }
    [Serializable] public class KoruCreatureDto { public string spoken; public string key; public string name; public string element; public int stage; public int level; public int hp; public int max_hp; public int bond; public bool can_evolve; public KoruActionDto[] actions; public int xp; public int xp_next; public string sex_name; public bool stowed; }
    [Serializable] public class KoruBeastDto { public string key; public string name; public string element; public string story; public string habitat; public string seek_json; public bool seen; public bool befriended; public int owned; public int stage; public string shelf; public string spoken; }
    [Serializable] public class KoruShelfDto { public string key; public string label; }
    [Serializable] public class KoruChoiceDto { public string label; public bool selected; public string command_json; }
    [Serializable] public class KoruSettingRowDto { public string key; public string name; public string help; public string group; public string group_name; public KoruChoiceDto[] choices; public string spoken; }
    [Serializable] public class KoruLabelsDto { public string creatures; public string team; public string refuge; public string bestiary; public string close; public string seen; public string friend; public string with_you; public string refuge_empty; public string settings; public string scan_choose; public string scan_next; public string raining; public string rainbow; public string xp; public string male; public string female; public string both; public string story_recap; public string listen_again; public string more_actions; public string camera_left; public string camera_right; public string camera_closer; public string camera_further; public string auto_walk; public string map; public string big_map; public string big_map_help; public string stowed; public string coins; public string badges; public string bag; public string bag_empty; public string bag_nothing_now; public string favors; public string break_time; public string break_ok; public string adventure; public string seek; public string shelf_all; public string shelf_friends; public string shelf_seen; public string shelf_unknown; public string shelf_empty; public string listen; }
    [Serializable] public class KoruWildDto { public string key; public string name; public int level; public int hp; public int max_hp; public int trust; public bool resting; public string sex_name; public string rival_team; }
    [Serializable] public class KoruActionDto { public string label; public string spoken; public string command_json; public bool has_spot; public float east; public float north; }
    [Serializable] public class KoruQuestDto { public string title; public string goal; public string[] recap; }
    [Serializable] public class KoruItemDto { public string name; public int count; }
    [Serializable] public class KoruSettingsDto { public string hand; public string text_speed; public int target_scale; public bool haptics; public bool reduce_motion; public bool high_contrast; public bool gentle; public bool hard; public bool scan; public int scan_ms; public bool read_aloud; public int break_min; public int repeat_ms; public int hold_ms; public string edge_mark; }
    [Serializable] public class KoruBagEntryDto { public string spoken; public string name; public string help; public string pocket; public int count; public KoruActionDto[] actions; }
    [Serializable] public class KoruStateDto { public string place; public string place_name; public string zone_name; public bool raining; public bool rainbow; public bool in_battle; public KoruCreatureDto[] team; public KoruCreatureDto[] refuge; public int team_size; public KoruBeastDto[] bestiary; public KoruLabelsDto labels; public KoruSettingRowDto[] settings_screen; public int text_delay_ms; public string speech_lang; public float speech_rate; public KoruWildDto battle; public KoruItemDto[] inventory; public int coins; public int badges; public string[] badge_list; public string[] favor_list; public string[] adventure; public KoruBagEntryDto[] bag; public KoruQuestDto quest; public KoruQuestDto story; public bool story_done; public KoruSettingsDto settings; public KoruActionDto[] actions; public string[] bearings; public KoruShelfDto[] shelves; public string goals_spoken; }
    [Serializable] public class KoruEventDto { public string kind; public string text; }
    [Serializable] public class KoruEffectDto { public string target; public int anim; public string particles; public int count; public float delay; public float duration; public bool haptic; }
    [Serializable] public class KoruSpeakDto { public string text; public string lang; public float rate; }
    [Serializable] public class KoruResultDto { public bool ok; public string error; public KoruEventDto[] events; public KoruEffectDto[] effects; public KoruSpeakDto speak; public KoruStateDto state; }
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
        /// The shelf of the bestiary shown (`all`, `friends`, `seen`, `unknown`).
        string rosterShelf = "all";
        Vector2 settingsScroll;
        bool storyOpen;
        /// "Break reminder": minutes played since the last break, and the reminder shown.
        float playedSeconds;
        bool breakDue;
        /// "Ignore repeated taps": when a button of the game last played.
        float lastTap = -100f;
        /// "Hold duration": when the finger went down, whether it is still down, and
        /// whether the event comes from keys (keys and switches always play).
        float pressStart = -100f;
        bool pressing;
        bool byKey;
        /// The big map over the world: a bigger touch to choose where to go.
        bool bigMapOpen;
        bool bagOpen;
        Vector2 bagScroll;
        // A button that draws nothing: the story banner can be touched.
        GUIStyle tapArea;
        Vector2 storyScroll;
        bool contrast;
        float lineStart;
        float scanStart;
        // Scanning step by step: how many times "Next" moved the light on.
        int scanSteps;
        // A switch (Space or Enter, from a switch interface) held down: it plays once.
        bool switchHeld;
        // "Read aloud": the last thing said (to hear it again), and the lit button already
        // named while scanning (its place, in which round of scanning).
        KoruSpeakDto lastSpeech;
        // More than six buttons: they come in pages, the last button turns the page.
        int page;
        int announcedLit = -1;
        float announcedRound = -1f;
        Vector2 downAt;
        bool down;
        Vector2 stick;
        bool steering;
        bool wasSteering;
        /// Walking on its own, straight ahead of the view, without holding the joystick.
        bool cruising;
        float nextStep;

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
            // 30 pictures a second at most, 15 when nothing moves (see Update): the battery
            // lasts.
            QualitySettings.vSyncCount = 0;
            Application.targetFrameRate = 30;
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
            // A save this version cannot read is kept aside, never written over.
            client = KoruSaveFile.Open(savePath, (ulong)DateTime.UtcNow.Ticks, Language());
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
            mapStale = true;
            bigMapStale = true;
            scene.Haptics = state.settings == null || state.settings.haptics;
            scene.Show(client);
        }

        /// A tap on a button of the game: played, unless "ignore repeated taps" is on and
        /// it comes too soon after the last one (a tremor, a stiff hand tapping twice).
        bool Tap(string commandJson)
        {
            return Counts() && Play(commandJson);
        }

        /// Whether a press on a button counts, by the player's settings (also for the
        /// buttons that change only the screen, such as the shelves of the bestiary).
        bool Counts()
        {
            // "Hold duration": a touch let go too soon (a brush, a spasm) does not play.
            int holdMs = state != null && state.settings != null ? state.settings.hold_ms : 0;
            if (holdMs > 0 && !byKey && (Time.unscaledTime - pressStart) * 1000f < holdMs) return false;
            int repeatMs = state != null && state.settings != null ? state.settings.repeat_ms : 0;
            float since = Time.unscaledTime - lastTap;
            if (repeatMs > 0 && since >= 0f && since * 1000f < repeatMs) return false;
            lastTap = Time.unscaledTime;
            return true;
        }

        /// Plays a command; false when the game refuses it.
        bool Play(string commandJson)
        {
            var result = JsonUtility.FromJson<KoruResultDto>(client.Apply(commandJson));
            if (!result.ok) return false;
            Refresh(result.state);
            scene.Feel(result.effects);
            page = 0;
            KoruVoice.Say(result.speak);
            if (result.speak != null && !string.IsNullOrEmpty(result.speak.text)) lastSpeech = result.speak;
            foreach (var e in result.events) log.Add(Plain(e.text));
            lineStart = Time.time;
            scanStart = Time.time;
            scanSteps = 0;
            // Playing on after the break reminder: it closes, the count starts again.
            if (breakDue) { breakDue = false; playedSeconds = 0f; }
            while (log.Count > 3) log.RemoveAt(0);
            KoruSaveFile.Write(savePath, client.Save());
            return true;
        }

        /// The joystick: held, it walks the character that way (Update sends the steps).
        void Stick(Rect r)
        {
            var e = Event.current;
            var centre = r.center;
            float radius = r.width * 0.5f;
            if (e.type == EventType.MouseDown && e.button == 0 && r.Contains(e.mousePosition))
            {
                steering = true;
                nextStep = 0f;
            }
            if (steering && (e.type == EventType.MouseDown || e.type == EventType.MouseDrag))
            {
                var d = (e.mousePosition - centre) / radius;
                if (d.magnitude > 1f) d = d.normalized;
                stick = new Vector2(d.x, -d.y);
                e.Use();
            }
            else if (steering && e.type == EventType.MouseUp)
            {
                steering = false;
                stick = Vector2.zero;
                e.Use();
            }
            GUI.Box(r, GUIContent.none, panel);
            float k = r.width * 0.4f;
            var knob = new Rect(centre.x + stick.x * radius * 0.6f - k * 0.5f, centre.y - stick.y * radius * 0.6f - k * 0.5f, k, k);
            GUI.Box(knob, GUIContent.none, main);
        }

        /// The app in the background is a break: the count starts again.
        void OnApplicationPause(bool paused)
        {
            if (paused) playedSeconds = 0f;
        }

        void Update()
        {
            if (scene == null) return;
            // "Break reminder": after the chosen minutes of play, a gentle message (read
            // aloud too when the voice reads).
            int breakMin = state != null && state.settings != null ? state.settings.break_min : 0;
            if (breakMin > 0 && !breakDue)
            {
                playedSeconds += Time.unscaledDeltaTime;
                if (playedSeconds >= breakMin * 60f)
                {
                    breakDue = true;
                    if (state.settings.read_aloud && state.labels != null)
                        KoruVoice.Say(new KoruSpeakDto { text = Plain(state.labels.break_time), lang = state.speech_lang, rate = state.speech_rate });
                }
            }
            if (state == null || state.in_battle)
            {
                steering = false;
                cruising = false;
            }
            // The character walks every frame while the joystick is held (or on its own,
            // straight ahead of the view); let go, the game learns where it stops.
            // A place touched on the little map: the character walks there on its own,
            // until the joystick takes over.
            var guide = Vector2.zero;
            bool guided = false;
            if (steering) scene.StopHeading();
            else if (!cruising && scene.Guide(out guide)) guided = guide.x != 0f || guide.y != 0f;
            bool walking = steering || cruising || guided;
            var push = steering ? stick : (cruising ? new Vector2(0f, 1f) : guide);
            scene.Drive(push.x, push.y);
            if (!walking && wasSteering)
            {
                string stop = scene.Settle();
                if (stop != null) Play(stop);
            }
            wasSteering = walking;
            if (!walking || Time.time < nextStep) return;
            nextStep = Time.time + 0.25f;
            string command = scene.Steer(push.x, push.y);
            if (command != null) Play(command);
            else if (guided) scene.StopHeading();
        }

        /// A tap on the world itself, not on a button (the buttons take their taps first):
        /// Rust's director says what it means; the first command the game accepts is played.
        Vector2 lastDrag;

        void WorldTap()
        {
            var e = Event.current;
            if (e.type == EventType.MouseDown && e.button == 0)
            {
                downAt = e.mousePosition;
                lastDrag = e.mousePosition;
                down = true;
            }
            else if (e.type == EventType.MouseDrag && e.button == 0 && down)
            {
                // A drag across the world turns the camera around the character; up or
                // down, it tilts it.
                if ((e.mousePosition - downAt).magnitude > unit * 0.5f)
                {
                    scene.Orbit((e.mousePosition.x - lastDrag.x) * 0.35f);
                    scene.Tilt((e.mousePosition.y - lastDrag.y) * 0.2f);
                }
                lastDrag = e.mousePosition;
            }
            else if (e.type == EventType.ScrollWheel)
            {
                // The wheel brings the camera closer or further.
                scene.Zoom(Mathf.Pow(1.08f, e.delta.y));
                e.Use();
            }
            else if (e.type == EventType.MouseUp && e.button == 0 && down)
            {
                down = false;
                if ((e.mousePosition - downAt).magnitude > unit * 0.5f) return;
                foreach (var command in scene.Tap(e.mousePosition.x, e.mousePosition.y))
                {
                    if (Play(command)) break;
                }
            }
        }

        /// The word for the coins, in the language of the game (« pièces »).
        static string coinWord = "";

        /// The texts without the pictograms the default font cannot draw. A price keeps
        /// its unit, in words: « 15 » and the coin picture read « 15 pièces ».
        static string Plain(string s)
        {
            if (string.IsNullOrEmpty(s)) return s;
            if (coinWord.Length > 0)
                for (int d = 0; d <= 9; d++) s = s.Replace(d + " \U0001FA99", d + " " + coinWord);
            var b = new StringBuilder(s.Length);
            foreach (char c in s)
            {
                if (char.IsSurrogate(c) || (c >= 0x2600 && c <= 0x27BF) || (c >= 0x2B00 && c <= 0x2BFF) || c == 0xFE0F || c == 0x200D) continue;
                b.Append(c);
            }
            return b.ToString().Trim();
        }

        /// How the camera looks, as the maps turn: the way it looks is up.
        float CameraTurn(float otherwise)
        {
            var cam = Camera.main;
            if (cam == null) return otherwise;
            var f = cam.transform.forward;
            if (f.x * f.x + f.z * f.z <= 1e-6f) return otherwise;
            return -90f - Mathf.Atan2(-f.z, f.x) * Mathf.Rad2Deg;
        }

        /// On which side of the screen the thing a button is about stands, after its label:
        /// « · à gauche » (the arrow left out, the font has none), for a player who tends to
        /// overlook one side. Turns with the camera. The voice says it after a comma
        /// (`between` ", ").
        string Bearing(KoruActionDto a, string between = " · ")
        {
            var words = state != null ? state.bearings : null;
            if (a == null || !a.has_spot || words == null) return "";
            int b = KoruNative.koru_view_bearing(a.east, a.north, CameraTurn(mapTurn));
            if (b < 0 || b >= words.Length || string.IsNullOrEmpty(words[b])) return "";
            string w = words[b];
            return between + w.Substring(w.IndexOf(' ') + 1);
        }

        /// With "edge marker", a button whose thing is on the overlooked side (ahead,
        /// beside or behind) gets the same bright band along that edge.
        void SideMark(Rect at, KoruActionDto a)
        {
            string edge = state != null && state.settings != null ? state.settings.edge_mark : null;
            if (a == null || !a.has_spot || (edge != "left" && edge != "right")) return;
            int b = KoruNative.koru_view_bearing(a.east, a.north, CameraTurn(mapTurn));
            bool onLeft = b >= 5 && b <= 7, onRight = b >= 1 && b <= 3;
            if ((edge == "left" && !onLeft) || (edge == "right" && !onRight)) return;
            var tex = Image(state.settings.high_contrast ? "edge_mark_contrast" : "edge_mark", 96);
            float w = Mathf.Max(4f, at.height * 0.12f);
            if (tex != null) GUI.DrawTexture(new Rect(edge == "left" ? at.x : at.xMax - w, at.y, w, at.height), tex, ScaleMode.StretchToFill);
        }

        Texture2D bigMapTexture;
        KoruPlaceDto[] bigMapPlaces = new KoruPlaceDto[0];
        float bigMapTurn;
        bool bigMapStale = true;

        /// The big map (160 m around), over the world: a touch on it and the character
        /// walks there on its own.
        void BigMapScreen(Rect safe, float u, float pad, bool left, KoruLabelsDto labels)
        {
            var area = new Rect(safe.x + pad, safe.y + pad, safe.width - pad * 2, safe.height - pad * 2);
            GUI.Box(area, GUIContent.none, panel);
            float bw = Mathf.Min(area.width * 0.4f, u * 5f);
            var close = new Rect(left ? area.x + pad : area.xMax - pad - bw, area.y + pad, bw, u * 1.4f);
            if (GUI.Button(close, labels.close ?? "×", main)) { bigMapOpen = false; return; }
            GUI.Label(new Rect(left ? close.xMax + pad : area.x + pad * 2, area.y + pad, area.width - bw - pad * 4, u * 1.4f), labels.big_map, title);
            GUI.Label(new Rect(area.x + pad * 2, close.yMax + pad, area.width - pad * 4, u * 1.2f), labels.big_map_help, small);
            float top = close.yMax + pad * 2 + u * 1.2f;
            // Under the map, a button for each place to go: one press (the switch too). On
            // a wide screen (a phone on its side), the map on one side and the places on
            // the side of the hand, in as many columns as their height needs, each button
            // five units wide at least. Upright, two columns, or three when the map would be
            // too small and the buttons stay four units wide: whichever gives the bigger map.
            float bh = u * 1.4f;
            float gap = pad * 0.5f;
            int n = bigMapPlaces.Length;
            float room = area.yMax - top - pad * 2;
            int stackedCols = 2;
            float stackedSide = Mathf.Min(area.width - pad * 4, room - pad - (n + 1) / 2 * (bh + gap));
            float threeSide = Mathf.Min(area.width - pad * 4, room - pad - (n + 2) / 3 * (bh + gap));
            if (stackedSide < u * 4f && threeSide > stackedSide && (area.width - pad * 6) / 3f >= u * 4f)
            {
                stackedCols = 3;
                stackedSide = threeSide;
            }
            int maxRows = Mathf.Max(1, Mathf.FloorToInt((room + gap) / (bh + gap)));
            int cols = Mathf.Max(1, (n + maxRows - 1) / maxRows);
            float wideSide = Mathf.Min(room, area.width - pad * 6 - cols * u * 5f - (cols - 1) * pad);
            bool wide = area.width > area.height && wideSide > stackedSide;
            float side = wide ? wideSide : stackedSide;
            Rect r;
            float listX, listY, colW;
            if (wide)
            {
                r = new Rect(left ? area.xMax - pad * 2 - side : area.x + pad * 2, top, side, side);
                listX = left ? area.x + pad * 2 : r.xMax + pad * 2;
                listY = top;
                colW = (area.width - side - pad * 6 - (cols - 1) * pad) / cols;
            }
            else
            {
                cols = stackedCols;
                r = new Rect(area.center.x - side * 0.5f, top, side, side);
                listX = area.x + pad * 2;
                listY = r.yMax + pad;
                colW = (area.width - pad * 4 - (cols - 1) * pad) / cols;
            }
            var e = Event.current;
            if (e != null && e.type == EventType.Repaint && (bigMapStale || bigMapTexture == null))
            {
                bigMapTurn = CameraTurn(bigMapTurn);
                var handle = client.MapImage(512, bigMapTurn, 160f);
                if (handle != IntPtr.Zero)
                {
                    int s = (int)KoruNative.koru_view_image_size(handle);
                    var rgba = new byte[s * s * 4];
                    KoruNative.koru_view_image_copy(handle, rgba);
                    KoruNative.koru_view_image_free(handle);
                    if (bigMapTexture == null) bigMapTexture = new Texture2D(s, s, TextureFormat.RGBA32, false) { filterMode = FilterMode.Bilinear, wrapMode = TextureWrapMode.Clamp };
                    bigMapTexture.LoadRawTextureData(rgba);
                    bigMapTexture.Apply();
                }
                string placesJson = client.MapPlaces(160f);
                var places = string.IsNullOrEmpty(placesJson) ? null : JsonUtility.FromJson<KoruPlacesDto>("{\"list\":" + placesJson + "}");
                bigMapPlaces = places != null && places.list != null ? places.list : new KoruPlaceDto[0];
                bigMapStale = false;
            }
            if (bigMapTexture != null) GUI.DrawTexture(r, bigMapTexture, ScaleMode.ScaleToFit);
            int perCol = (bigMapPlaces.Length + cols - 1) / Mathf.Max(1, cols);
            for (int i = 0; i < bigMapPlaces.Length; i++)
            {
                var place = bigMapPlaces[i];
                // Upright, row by row in reading order; wide, down each column in turn.
                int col = wide ? i / Mathf.Max(1, perCol) : i % cols;
                int row = wide ? i % Mathf.Max(1, perCol) : i / cols;
                var b = new Rect(listX + col * (colW + pad), listY + row * (bh + gap), colW, bh);
                if (GUI.Button(b, Plain(place.label), Fit(button, Plain(place.label), b)))
                {
                    scene.HeadFor(place.east, place.north);
                    cruising = false;
                    bigMapOpen = false;
                    mapStale = true;
                    return;
                }
            }
            if (e != null && e.type == EventType.MouseDown && e.button == 0 && r.Contains(e.mousePosition))
            {
                float half = Mathf.Max(1f, r.width * 0.5f);
                float tu = (e.mousePosition.x - r.center.x) / half;
                float tv = (e.mousePosition.y - r.center.y) / half;
                if (scene.HeadForMap(tu, tv, bigMapTurn, 160f))
                {
                    cruising = false;
                    bigMapOpen = false;
                    mapStale = true;
                    e.Use();
                }
            }
        }

        Texture2D mapTexture;
        float mapTurn, mapTime = -1f;
        bool mapStale = true;

        /// The little map at the top: what is around, the way the camera looks up. Drawn by
        /// Rust again when the game changes or the camera turns.
        void Minimap(Rect r)
        {
            if (client == null) return;
            if (Event.current != null && Event.current.type == EventType.Repaint)
            {
                float turn = CameraTurn(mapTurn);
                bool turned = Mathf.Abs(Mathf.DeltaAngle(turn, mapTurn)) > 2f && Time.time - mapTime > 0.2f;
                if (mapStale || turned || mapTexture == null)
                {
                    var handle = client.MapImage(192, turn, 60f);
                    if (handle != IntPtr.Zero)
                    {
                        int s = (int)KoruNative.koru_view_image_size(handle);
                        var rgba = new byte[s * s * 4];
                        KoruNative.koru_view_image_copy(handle, rgba);
                        KoruNative.koru_view_image_free(handle);
                        if (mapTexture == null) mapTexture = new Texture2D(s, s, TextureFormat.RGBA32, false) { filterMode = FilterMode.Bilinear, wrapMode = TextureWrapMode.Clamp };
                        mapTexture.LoadRawTextureData(rgba);
                        mapTexture.Apply();
                    }
                    mapTurn = turn;
                    mapTime = Time.time;
                    mapStale = false;
                }
            }
            if (mapTexture != null) GUI.DrawTexture(r, mapTexture, ScaleMode.ScaleToFit);
            // A touch on it: the character walks there on its own.
            var e = Event.current;
            if (e != null && e.type == EventType.MouseDown && e.button == 0 && r.Contains(e.mousePosition))
            {
                float half = Mathf.Max(1f, r.width * 0.5f);
                float tu = (e.mousePosition.x - r.center.x) / half;
                float tv = (e.mousePosition.y - r.center.y) / half;
                if (scene.HeadForMap(tu, tv, mapTurn, 60f))
                {
                    cruising = false;
                    mapStale = true;
                    e.Use();
                }
            }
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

        /// A label too long for its button: the same style with smaller letters, a step at
        /// a time down to seven tenths, until it fits in the button (which keeps its size, so
        /// nothing moves and nothing is cut).
        GUIStyle Fit(GUIStyle style, string label, Rect r)
        {
            var content = new GUIContent(label);
            if (style.CalcHeight(content, r.width) <= r.height) return style;
            int floor = Mathf.RoundToInt(style.fontSize * 0.7f);
            var fitted = style;
            for (int size = style.fontSize - 1; size >= floor; size--)
            {
                string key = FittedKey(style) + ":" + size;
                if (!fittedStyles.TryGetValue(key, out fitted))
                {
                    fitted = new GUIStyle(style) { fontSize = size };
                    fittedStyles[key] = fitted;
                }
                if (fitted.CalcHeight(content, r.width) <= r.height) break;
            }
            return fitted;
        }

        readonly System.Collections.Generic.Dictionary<string, GUIStyle> fittedStyles = new System.Collections.Generic.Dictionary<string, GUIStyle>();

        string FittedKey(GUIStyle style)
        {
            return style == main ? "main" : style == button ? "button" : "other";
        }

        void Styles(float u)
        {
            bool wantContrast = state.settings != null && state.settings.high_contrast;
            if (text != null && Mathf.Approximately(unit, u) && contrast == wantContrast) return;
            unit = u;
            contrast = wantContrast;
            fittedStyles.Clear();
            var light = new Color(0.95f, 0.97f, 0.94f);
            text = new GUIStyle(GUI.skin.label) { fontSize = Mathf.RoundToInt(u * 0.5f), wordWrap = true };
            tapArea = new GUIStyle();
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

        /// "Hold duration": a bar fills along the bottom of the button held, until it plays.
        void HoldFill(Rect r)
        {
            int holdMs = state.settings != null ? state.settings.hold_ms : 0;
            var e = Event.current;
            if (holdMs <= 0 || !pressing || e == null || e.type != EventType.Repaint || !r.Contains(e.mousePosition)) return;
            float k = Mathf.Clamp01((Time.unscaledTime - pressStart) * 1000f / holdMs);
            float h = Mathf.Max(4f, r.height * 0.12f);
            GUI.DrawTexture(new Rect(r.x, r.yMax - h, r.width * k, h), Image(state.settings.high_contrast ? "edge_mark_contrast" : "bar_xp", 96), ScaleMode.StretchToFill);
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
            // Step by step: the light only moves on with "Next".
            if (state.settings.scan_ms == 0) return scanSteps % count;
            float ms = Mathf.Max(600, state.settings.scan_ms);
            return Mathf.FloorToInt((Time.time - scanStart) * 1000f / ms) % count;
        }

        void OnGUI()
        {
            if (state == null) return;
            var touch = Event.current;
            if (touch != null && (touch.type == EventType.MouseDown || touch.type == EventType.MouseDrag)) scene.Wake();
            if (touch != null)
            {
                byKey = touch.type == EventType.KeyDown;
                if (touch.type == EventType.MouseDown && touch.button == 0) { pressStart = Time.unscaledTime; pressing = true; }
                if (touch.type == EventType.MouseUp) pressing = false;
            }
            Rect safe = Screen.safeArea;
            safe.y = Screen.height - safe.yMax;
            float scale = state.settings != null && state.settings.target_scale > 0 ? state.settings.target_scale / 125f : 1f;
            // The unit of size: a fifteenth of the short side of a phone; a tablet gets the
            // unit of a phone as tall. Bigger targets stop where the screen could no longer
            // hold the game: twelve units high on a wide screen, twenty upright.
            float u = Mathf.Min(Mathf.Min(safe.width, safe.height) / 15f, Mathf.Max(safe.width, safe.height) / 24f) * scale;
            u = Mathf.Min(u, safe.height / (safe.width > safe.height * 1.2f ? 12f : 20f));
            Styles(u);
            float pad = u * 0.35f;
            bool left = state.settings != null && state.settings.hand == "Left";
            var labels = state.labels ?? new KoruLabelsDto();
            coinWord = (labels.coins ?? "").ToLowerInvariant();
            // The back button of Android (Escape on a keyboard) closes the screen on top,
            // in the order they are drawn: the team, the settings, the bag, the big map,
            // the story.
            if (touch != null && touch.type == EventType.KeyDown && touch.keyCode == KeyCode.Escape)
            {
                bool closed = true;
                if (roster) roster = false;
                else if (settingsOpen) settingsOpen = false;
                else if (bagOpen) bagOpen = false;
                else if (bigMapOpen) bigMapOpen = false;
                else if (storyOpen) storyOpen = false;
                else closed = false;
                if (closed) touch.Use();
            }
            // "Edge marker": a bright band along the edge that is overlooked, under all the
            // rest, on every screen.
            string edge = state.settings != null ? state.settings.edge_mark : null;
            if (edge == "left" || edge == "right")
            {
                float ew = u * 0.3f;
                var edgeTex = Image(state.settings.high_contrast ? "edge_mark_contrast" : "edge_mark", 96);
                if (edgeTex != null) GUI.DrawTexture(new Rect(edge == "left" ? safe.x : safe.xMax - ew, safe.y, ew, safe.height), edgeTex, ScaleMode.StretchToFill);
            }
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
            if (bagOpen)
            {
                BagScreen(safe, u, pad, left, labels);
                return;
            }
            if (bigMapOpen && !state.in_battle)
            {
                BigMapScreen(safe, u, pad, left, labels);
                return;
            }
            if (storyOpen)
            {
                StoryScreen(safe, u, pad, left, labels);
                return;
            }
            if (breakDue)
            {
                // The break reminder, over the world: the words of the game, and one big
                // button (any command played closes it too).
                var area = new Rect(safe.x + pad, safe.y + safe.height * 0.3f, safe.width - pad * 2, u * 6f);
                GUI.Box(area, GUIContent.none, panel);
                GUI.Label(new Rect(area.x + pad * 2, area.y + pad * 2, area.width - pad * 4, u * 3.4f), Plain(labels.break_time), text);
                if (GUI.Button(new Rect(area.x + pad * 2, area.yMax - u * 1.8f, area.width - pad * 4, u * 1.4f), labels.break_ok ?? "OK", main))
                {
                    breakDue = false;
                    playedSeconds = 0f;
                }
                return;
            }

            // Top: the quest, and the hand switch on the side of the other hand.
            var top = new Rect(safe.x + pad, safe.y + pad, safe.width - pad * 3 - u * 1.8f, u * 2.1f);
            if (left) top.x = safe.x + pad * 2 + u * 1.8f;
            GUI.Box(top, GUIContent.none, panel);
            GUI.DrawTexture(new Rect(top.x + pad, top.y + pad, u * 1.3f, u * 1.3f), Image("logo", 96), ScaleMode.ScaleToFit);
            // The story first, while it goes on; then the quests of the journal.
            var banner = state.story != null && !string.IsNullOrEmpty(state.story.goal) && !state.story_done ? state.story : state.quest;
            // "Read aloud": hear what to do now (story, quest, favours), at the end of the banner.
            bool hearGoals = state.settings != null && state.settings.read_aloud && !string.IsNullOrEmpty(state.goals_spoken);
            float gw = hearGoals ? Mathf.Min(u * 3.4f, top.width * 0.3f) : 0f;
            if (banner != null && !string.IsNullOrEmpty(banner.title))
            {
                GUI.Label(new Rect(top.x + u * 1.9f, top.y + pad * 0.6f, top.width - u * 2.2f - gw, u * 0.8f), banner.title, title);
                GUI.Label(new Rect(top.x + u * 1.9f, top.y + u * 0.85f, top.width - u * 2.2f - gw, u * 1.2f), banner.goal, small);
            }
            if (hearGoals)
            {
                var hearRect = new Rect(top.xMax - pad - gw, top.y + pad, gw, top.height - pad * 2);
                if (GUI.Button(hearRect, Plain(labels.listen ?? ""), button) && Counts())
                    KoruVoice.Say(new KoruSpeakDto { text = state.goals_spoken, lang = state.speech_lang, rate = state.speech_rate });
                HoldFill(hearRect);
            }
            // Touching the story opens what everyone said so far.
            if (state.story != null && state.story.recap != null && state.story.recap.Length > 0
                && GUI.Button(top, "", tapArea)) { storyOpen = true; storyScroll = Vector2.zero; }
            var handRect = new Rect(left ? safe.x + pad : safe.xMax - pad - u * 1.8f, safe.y + pad, u * 1.8f, u * 2.1f);
            if (GUI.Button(handRect, left ? "◀" : "▶", button)) ToggleHand();
            var rosterRect = new Rect(handRect.x, handRect.yMax + pad * 0.5f, handRect.width, u * 1.3f);
            if (GUI.Button(rosterRect, (state.team != null ? state.team.Length : 0) + "/" + state.team_size, button)) roster = true;
            var settingsRect = new Rect(handRect.x, rosterRect.yMax + pad * 0.5f, handRect.width, u * 1.3f);
            if (GUI.Button(settingsRect, "Aa", button)) settingsOpen = true;
            var bagRect = new Rect(handRect.x, settingsRect.yMax + pad * 0.5f, handRect.width, u * 1.3f);
            if (GUI.Button(bagRect, labels.bag ?? "Sac", button)) { bagOpen = true; bagScroll = Vector2.zero; }
            // The big map, out of battles: a bigger touch to choose where to go.
            var bigMapRect = new Rect(handRect.x, bagRect.yMax + pad * 0.5f, handRect.width, u * 1.3f);
            if (!state.in_battle && GUI.Button(bigMapRect, labels.big_map ?? "Carte", button)) { bigMapOpen = true; bigMapStale = true; }

            // Wide screens (a phone on its side, a tablet): the buttons of the game get a
            // column of their own, between the story and the joystick, from under the quest
            // down; upright, they stack above the joystick, on the side of the hand. Nothing
            // covers the column of the hand switch (team, settings, bag, map).
            bool wide = safe.width > safe.height * 1.2f;
            float colW = u * 1.8f + pad;
            float colBottom = (state.in_battle ? bagRect : bigMapRect).yMax;
            float bw = Mathf.Min(safe.width * (wide ? 0.3f : 0.6f), u * 9.5f);
            float bh = u * 1.5f;
            float gap = pad * 0.5f;
            // The joystick in the corner of the hand, the view buttons beside it: two by two
            // when the column of the buttons leaves room (bigger buttons, easier to hit),
            // else one above the other.
            float size = u * 4.2f;
            var stickArea = new Rect(left ? safe.x + pad : safe.xMax - pad - size, safe.yMax - pad - size, size, size);
            // On a wide screen too short for both, the joystick moves in beside the column.
            bool shifted = wide && colBottom + pad > stickArea.y;
            if (shifted) stickArea.x += left ? colW : -colW;
            float stacked = (size - pad * 1.5f) / 4f;
            float grid = Mathf.Min((size - pad * 0.5f) / 2f, (bw - size - pad * 1.5f) / 2f);
            bool square = grid >= stacked;
            float cs = square ? grid : stacked;
            float block = size + pad + (square ? cs * 2f + gap : cs) + (shifted ? colW : 0f);
            float bx = left ? safe.x + pad : safe.xMax - pad - bw;
            if (wide) bx = left ? safe.x + pad + block + pad : safe.xMax - pad - block - pad - bw;
            // The story (place, wild creature, last lines): beside the column of the hand
            // switch; on a wide screen, on the other side of the buttons.
            float fx = wide ? (left ? bx + bw + pad : safe.x + pad) : (left ? safe.x + pad + colW : safe.x + pad);
            float fw = wide ? (left ? safe.xMax - pad - fx : bx - pad - fx) : safe.width - pad * 2 - colW;

            float y = top.yMax + pad;
            GUI.Label(new Rect(fx + pad, y, fw - pad * 2, u * 0.8f), state.zone_name + " · " + state.place_name + (state.raining ? " · " + labels.raining : "") + (state.rainbow ? " · " + labels.rainbow : ""), small);
            y += u * 0.8f;

            // The wild creature of a battle, under the quest.
            if (state.in_battle && state.battle != null && !string.IsNullOrEmpty(state.battle.key))
            {
                var b = state.battle;
                float foeW = Mathf.Min(u * 7.2f, fw);
                var r = new Rect(fx + fw - foeW, y, foeW, u * 2.4f);
                GUI.Box(r, GUIContent.none, panel);
                Portrait(new Rect(r.x + pad, r.y + pad, u * 1.6f, u * 1.6f), b.key, 0);
                GUI.Label(new Rect(r.x + u * 2.1f, r.y + pad * 0.5f, r.width - u * 2.4f, u * 0.8f), b.name + "  " + b.level + "  · " + b.sex_name, title);
                Bar(new Rect(r.x + u * 2.1f, r.y + u * 1.0f, r.width - u * 2.5f, u * 0.4f), b.hp, b.max_hp, "bar_energy");
                // Against Kaï: his team, instead of the trust to win.
                if (!string.IsNullOrEmpty(b.rival_team))
                    GUI.Label(new Rect(r.x + u * 2.1f, r.y + u * 1.45f, r.width - u * 2.5f, u * 0.8f), b.rival_team, small);
                else
                    Bar(new Rect(r.x + u * 2.1f, r.y + u * 1.6f, r.width - u * 2.5f, u * 0.4f), b.trust, 100, "bar_trust");
                y = r.yMax + pad;
            }

            // The last lines of the story, as many as leave room for the first creature of
            // the team below (one at least).
            bool reading = state.settings != null && state.settings.read_aloud;
            bool scanning = state.settings != null && state.settings.scan;
            Rect again = new Rect(0, 0, 0, 0);
            if (log.Count > 0)
            {
                float teamTop = (scanning && !wide ? safe.yMax - pad * 2 - u * 2.4f : safe.yMax - pad) - u * 1.95f;
                float under = pad * 0.5f + (reading ? u * 1.2f + pad : 0f);
                int lines = Mathf.Clamp(Mathf.FloorToInt((teamTop - pad - under - y - u * 0.5f) / (u * 0.75f)), 1, log.Count);
                int skip = log.Count - lines;
                var r = new Rect(fx, y, fw, u * (0.75f * lines + 0.5f));
                GUI.Box(r, GUIContent.none, panel);
                for (int i = 0; i < lines; i++)
                {
                    string line = log[skip + i];
                    // The last line appears at the speed the player chose.
                    if (i == lines - 1 && state.text_delay_ms > 0)
                    {
                        int shown = Mathf.FloorToInt((Time.time - lineStart) * 1000f / state.text_delay_ms);
                        if (shown < line.Length) line = line.Substring(0, Mathf.Max(0, shown));
                    }
                    GUI.Label(new Rect(r.x + pad * 1.5f, r.y + pad * 0.7f + i * u * 0.75f, r.width - pad * 3, u * 0.8f), line, i == lines - 1 ? text : small);
                }
                y = r.yMax + pad * 0.5f;
                // "Read aloud": hear the last sentences again, on the side of the hand.
                if (reading)
                {
                    float aw = Mathf.Min(u * 5f, r.width);
                    again = new Rect(left ? r.x : r.xMax - aw, y, aw, u * 1.2f);
                    y = again.yMax + pad;
                }
            }

            // Bottom: the buttons of the game, from the bottom up, only where they leave the
            // story and the column of the hand switch uncovered. Scanning, one big button
            // along the bottom chooses; walking, "auto walk" comes first.
            bool walking = !state.in_battle && !scanning;
            float low = scanning ? safe.yMax - pad * 2 - u * 2.4f : walking && !wide ? stickArea.y - pad : safe.yMax - pad;
            float actionsLow = walking ? low - bh - gap : low;
            float high = wide ? top.yMax + pad : Mathf.Max(colBottom, y) + pad;
            int fit = Mathf.Clamp(Mathf.FloorToInt((actionsLow - high + gap) / (bh + gap)), 2, 6);

            var actions = state.actions ?? new KoruActionDto[0];
            // As many buttons as fit (six at most); with more, one less per page and "more
            // actions" turns the page, so every command of the game stays within reach.
            int perPage = actions.Length > fit ? fit - 1 : fit;
            int pages = Mathf.Max(1, (actions.Length + perPage - 1) / perPage);
            if (page >= pages) page = 0;
            int first = page * perPage;
            int shownHere = Mathf.Min(perPage, actions.Length - first);
            bool paged = pages > 1;
            string more = labels.more_actions + " (" + (page + 1) + "/" + pages + ")";
            int buttons = shownHere + (paged ? 1 : 0);
            // While scanning, "listen again" lights up after the buttons of the game.
            int lit = Lit(buttons + (reading ? 1 : 0));
            if (again.width > 0 && GUI.Button(again, labels.listen_again, lit == buttons ? main : button)) KoruVoice.Say(lastSpeech);

            // The little map, under the buttons at the top, on the side of the hand; not in a
            // battle, nor where the buttons at the bottom would cover it.
            if (!state.in_battle && lit < 0)
            {
                float ms = u * 4f;
                var mr = new Rect(left ? safe.x + pad : safe.xMax - pad - ms, Mathf.Max(y, colBottom + pad), ms, ms);
                float below = wide ? stickArea.y : actionsLow - fit * (bh + gap) + gap;
                if (mr.yMax + pad <= below) Minimap(mr);
            }

            float by = actionsLow - bh;
            // Scanning with "read aloud": the voice names each button as it lights up.
            if (lit >= 0 && reading && (lit != announcedLit || scanStart != announcedRound)
                && KoruVoice.Announce(lit < shownHere ? actions[first + lit].spoken + Bearing(actions[first + lit], ", ") : lit < buttons ? more : labels.listen_again, state.speech_lang, state.speech_rate))
            {
                announcedLit = lit;
                announcedRound = scanStart;
            }
            // Free movement: a joystick in the corner of the hand that plays.
            if (!state.in_battle && lit < 0)
            {
                Stick(stickArea);
                // The view, beside the joystick, for one hand: turn it, bring it closer or
                // further.
                // The column next to the joystick, and the one further out (two by two).
                float near = left ? stickArea.xMax + pad : stickArea.x - pad - cs;
                float far = left ? near + cs + gap : near - cs - gap;
                var views = new[] { "<", ">", "+", "-" };
                var tips = new[] { labels.camera_left, labels.camera_right, labels.camera_closer, labels.camera_further };
                for (int v = 0; v < 4; v++)
                {
                    // Two by two: turn on the first row, zoom on the second, left to right.
                    float vx = !square ? near : ((v % 2 == 0) == left ? near : far);
                    float vy = square ? stickArea.yMax - (2 - v / 2) * (cs + gap) + gap : stickArea.y + v * (cs + gap);
                    var vr = new Rect(vx, vy, cs, cs);
                    if (!GUI.Button(vr, new GUIContent(views[v], tips[v]), button)) continue;
                    if (v == 0) scene.Orbit(-45f);
                    else if (v == 1) scene.Orbit(45f);
                    else scene.Zoom(v == 2 ? 0.8f : 1.25f);
                }
                // Walking on its own, without holding the joystick: one hand is free, the
                // view buttons steer, the joystick takes over while touched.
                var cruise = new Rect(bx, low - bh, bw, bh);
                string walkLabel = (cruising ? ">> " : "") + labels.auto_walk;
                if (GUI.Button(cruise, walkLabel, Fit(cruising ? main : button, walkLabel, cruise)))
                {
                    cruising = !cruising;
                    nextStep = 0f;
                }
            }
            float ty = safe.yMax - pad;
            if (lit >= 0)
            {
                // Switches: a switch interface types Space or Enter. Enter chooses the lit
                // button, and Space too, or moves the light on step by step. Held down, a
                // switch plays once.
                var ev = Event.current;
                bool isSwitch = ev.keyCode == KeyCode.Space || ev.keyCode == KeyCode.Return || ev.keyCode == KeyCode.KeypadEnter;
                bool keyNext = false, keyChoose = false;
                if (isSwitch && ev.type == EventType.KeyUp)
                {
                    switchHeld = false;
                    ev.Use();
                }
                else if (isSwitch && ev.type == EventType.KeyDown)
                {
                    if (!switchHeld)
                    {
                        switchHeld = true;
                        keyNext = ev.keyCode == KeyCode.Space && state.settings.scan_ms == 0;
                        keyChoose = !keyNext;
                    }
                    ev.Use();
                }
                // Scanning: one big button along the bottom chooses the lit one.
                var choose = new Rect(safe.x + pad, safe.yMax - pad - u * 2.4f, safe.width - pad * 2, u * 2.4f);
                // On a wide screen, under the buttons and on the side of the hand only.
                if (wide) choose = left ? new Rect(choose.x, choose.y, bx + bw - choose.x, choose.height) : new Rect(bx, choose.y, safe.xMax - pad - bx, choose.height);
                // Step by step: "Next" beside "Choose" (on the side away from the hand), two
                // big buttons for two switches, nothing to do in time.
                if (state.settings.scan_ms == 0)
                {
                    float half = (choose.width - pad) * 0.5f;
                    var next = new Rect(left ? choose.x + half + pad : choose.x, choose.y, half, choose.height);
                    choose = new Rect(left ? choose.x : choose.x + half + pad, choose.y, half, choose.height);
                    if (GUI.Button(next, "> " + labels.scan_next, button) || keyNext)
                    {
                        scanSteps++;
                        return;
                    }
                }
                if (GUI.Button(choose, labels.scan_choose, main) || keyChoose)
                {
                    if (lit < shownHere)
                    {
                        Tap(actions[first + lit].command_json);
                        return;
                    }
                    if (lit < buttons)
                    {
                        page++;
                        scanStart = Time.time;
                        scanSteps = 0;
                        return;
                    }
                    KoruVoice.Say(lastSpeech);
                }
                HoldFill(choose);
                if (!wide) ty = choose.y - pad;
            }
            if (paged)
            {
                var style = lit == shownHere ? main : button;
                var moreRect = new Rect(bx, by, bw, bh);
                if (GUI.Button(moreRect, more, Fit(style, more, moreRect)))
                {
                    page++;
                    scanStart = Time.time;
                    scanSteps = 0;
                    return;
                }
                by -= bh + pad * 0.5f;
            }
            for (int i = shownHere - 1; i >= 0; i--)
            {
                var style = lit >= 0 ? (i == lit ? main : button) : (i == 0 && page == 0 ? main : button);
                var at = new Rect(bx, by, bw, bh);
                string label = Plain(actions[first + i].label) + Bearing(actions[first + i]);
                if (GUI.Button(at, label, Fit(style, label, at)))
                {
                    Tap(actions[first + i].command_json);
                    break;
                }
                SideMark(at, actions[first + i]);
                HoldFill(at);
                by -= bh + pad * 0.5f;
            }
            // The team on the other side, from the bottom up, as far as the story.
            float tx = left ? bx + bw + pad : safe.x + pad;
            float tw = left ? safe.xMax - pad - tx : bx - pad - tx;
            var team = state.team ?? new KoruCreatureDto[0];
            for (int i = 0; i < team.Length; i++)
            {
                var c = team[i];
                ty -= u * 1.95f;
                if (i > 0 && ty < y + pad) break;
                var r = new Rect(tx, ty, tw, u * 1.8f);
                GUI.Box(r, GUIContent.none, panel);
                Portrait(new Rect(r.x + pad * 0.5f, r.y + pad * 0.4f, u * 1.2f, u * 1.2f), c.key, c.stage);
                GUI.Label(new Rect(r.x + u * 1.45f, r.y + pad * 0.3f, r.width - u * 1.6f, u * 0.7f), c.name + " " + c.level + (c.can_evolve ? " +" : "") + " · " + c.sex_name, small);
                Bar(new Rect(r.x + u * 1.45f, r.y + u * 0.8f, r.width - u * 1.7f, u * 0.28f), c.hp, c.max_hp, "bar_energy");
                Bar(new Rect(r.x + u * 1.45f, r.y + u * 1.15f, r.width - u * 1.7f, u * 0.2f), c.bond, 100, "bar_bond");
                // Experience toward the next level, in battles too.
                Bar(new Rect(r.x + u * 1.45f, r.y + u * 1.45f, r.width - u * 1.7f, u * 0.2f), c.xp, c.xp_next, "bar_xp");
                if (state.in_battle) break;
            }
            WorldTap();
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
            var all = state.bestiary ?? new KoruBeastDto[0];
            var shelves = state.shelves ?? new KoruShelfDto[0];
            // Only the species of the shelf chosen: friends, met, still to find, or all.
            var beasts = rosterShelf == "all" ? all : System.Array.FindAll(all, b => b.shelf == rosterShelf);
            float row = u * 2.9f;
            float shelfRows = shelves.Length > 0 ? (shelves.Length + 1) / 2 * u * 1.25f + pad : 0f;
            var view = new Rect(area.x + pad, close.yMax + pad, area.width - pad * 2, area.yMax - close.yMax - pad * 2);
            float w = view.width - u * 0.6f;
            // The species two by two when the screen is wide enough (a phone on its side, a
            // tablet): twice as many in sight, each card as wide as on a phone upright.
            int bcols = w >= u * 22f ? 2 : 1;
            float cardW = (w - (bcols - 1) * pad) / bcols;
            int cardRows = Mathf.Max(1, (beasts.Length + bcols - 1) / bcols);
            float height = u * 1.2f + team.Length * row + u * 1.2f + Mathf.Max(1, refuge.Length) * row + u * 1.2f + shelfRows + cardRows * u * 4.6f;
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
            foreach (var b in all) if (b.befriended) friends++;
            GUI.Label(new Rect(0, y, w, u), labels.bestiary + " (" + friends + "/" + all.Length + ")", title);
            y += u * 1.2f;
            // The shelves, two by two, each with how many it holds; the chosen one lit.
            float shelfW = (w - pad) / 2f;
            for (int s = 0; s < shelves.Length; s++)
            {
                var sh = shelves[s];
                int n = 0;
                foreach (var b in all) if (sh.key == "all" || b.shelf == sh.key) n++;
                var sr = new Rect((s % 2) * (shelfW + pad), y + (s / 2) * u * 1.25f, shelfW, u * 1.1f);
                if (GUI.Button(sr, sh.label + " (" + n + ")", sh.key == rosterShelf ? main : button) && Counts())
                {
                    rosterShelf = sh.key;
                }
                HoldFill(sr);
            }
            y += shelfRows;
            if (beasts.Length == 0) GUI.Label(new Rect(0, y, w, u), labels.shelf_empty, small);
            for (int k = 0; k < beasts.Length; k++)
            {
                var b = beasts[k];
                float cy = y + (k / bcols) * u * 4.6f;
                // Only the rows in sight are drawn: a long list stays light.
                if (cy + u * 4.6f < rosterScroll.y || cy > rosterScroll.y + view.height) continue;
                var r = new Rect((k % bcols) * (cardW + pad), cy, cardW, u * 4.4f);
                GUI.Box(r, GUIContent.none, panel);
                if (b.seen) Portrait(new Rect(r.x + pad, r.y + pad, u * 1.8f, u * 1.8f), b.key, b.stage);
                else
                {
                    // Not met yet: its silhouette, as on the website.
                    var shadow = Image("silhouette:" + b.key + ":" + b.stage, 96);
                    if (shadow != null) GUI.DrawTexture(new Rect(r.x + pad, r.y + pad, u * 1.8f, u * 1.8f), shadow, ScaleMode.ScaleToFit);
                    else GUI.Label(new Rect(r.x + pad, r.y + pad, u * 1.8f, u * 1.8f), "?", title);
                }
                string badge = b.befriended ? labels.friend : (b.seen ? labels.seen : "");
                if (b.owned > 0) badge += " · " + b.owned + " " + labels.with_you;
                GUI.Label(new Rect(r.x + u * 2.3f, r.y + pad * 0.5f, r.width - u * 2.5f, u * 0.8f), b.name + (b.seen ? "  ·  " + b.element : ""), text);
                // What it is, then where to find it (the silhouettes too: a reason to go).
                string about = (badge.Length > 0 ? badge + " — " : "") + b.story;
                if (!string.IsNullOrEmpty(b.habitat)) about = about.Length > 0 ? about + "\n" + Plain(b.habitat) : Plain(b.habitat);
                GUI.Label(new Rect(r.x + u * 2.3f, r.y + u * 0.8f, r.width - u * 2.5f, u * 2.4f), about, small);
                // Not a friend yet: one tap walks to where it lives, back in the world.
                if (!string.IsNullOrEmpty(b.seek_json))
                {
                    // Half the row at most: « Écouter » may sit beside it.
                    float sw = Mathf.Min((r.width - pad * 3) / 2f, u * 4f);
                    var seek = new Rect(left ? r.x + pad : r.xMax - pad - sw, r.y + u * 3.25f, sw, u * 1.05f);
                    if (GUI.Button(seek, Plain(labels.seek ?? ""), button))
                    {
                        GUI.EndScrollView();
                        if (Tap(b.seek_json)) roster = false;
                        return;
                    }
                    HoldFill(seek);
                }
                // "Read aloud": hear who it is and where it lives, on the other side.
                if (state.settings != null && state.settings.read_aloud && !string.IsNullOrEmpty(b.spoken))
                {
                    float lw = Mathf.Min((r.width - pad * 3) / 2f, u * 4f);
                    var hear = new Rect(left ? r.xMax - pad - lw : r.x + pad, r.y + u * 3.25f, lw, u * 1.05f);
                    if (GUI.Button(hear, Plain(labels.listen ?? ""), button) && Counts())
                        KoruVoice.Say(new KoruSpeakDto { text = b.spoken, lang = state.speech_lang, rate = state.speech_rate });
                    HoldFill(hear);
                }
            }
            GUI.EndScrollView();
        }

        /// The story so far, to read again at one's own pace: every line comes from the game.
        void StoryScreen(Rect safe, float u, float pad, bool left, KoruLabelsDto labels)
        {
            var area = new Rect(safe.x + pad, safe.y + pad, safe.width - pad * 2, safe.height - pad * 2);
            GUI.Box(area, GUIContent.none, panel);
            float bw = Mathf.Min(area.width * 0.4f, u * 5f);
            var close = new Rect(left ? area.x + pad : area.xMax - pad - bw, area.y + pad, bw, u * 1.4f);
            if (GUI.Button(close, labels.close ?? "×", main)) { storyOpen = false; return; }
            string heading = labels.story_recap ?? "";
            GUI.Label(new Rect(left ? close.xMax + pad : area.x + pad * 2, area.y + pad, area.width - bw - pad * 4, u * 1.4f), heading, title);
            var lines = (state.story != null ? state.story.recap : null) ?? new string[0];
            var view = new Rect(area.x + pad, close.yMax + pad, area.width - pad * 2, area.yMax - close.yMax - pad * 2);
            float w = view.width - u * 0.6f;
            // Room for each line, from its length and the size of the letters.
            float letter = Mathf.Max(8f, text.fontSize * 0.52f);
            float lineHeight = text.fontSize * 1.45f;
            var heights = new float[lines.Length];
            float total = 0f;
            for (int i = 0; i < lines.Length; i++)
            {
                int rows = Mathf.Max(1, Mathf.FloorToInt(lines[i].Length * letter / Mathf.Max(1f, w - pad * 2)) + 1);
                heights[i] = rows * lineHeight + pad * 2;
                total += heights[i] + pad;
            }
            storyScroll = GUI.BeginScrollView(view, storyScroll, new Rect(0, 0, w, total));
            float y = 0f;
            for (int i = 0; i < lines.Length; i++)
            {
                var r = new Rect(0, y, w, heights[i]);
                GUI.Box(r, GUIContent.none, panel);
                GUI.Label(new Rect(r.x + pad, r.y + pad, r.width - pad * 2, r.height - pad * 2), (i + 1) + ". " + lines[i], text);
                y += heights[i] + pad;
            }
            GUI.EndScrollView();
        }

        /// The bag, pocket by pocket: each thing, how many, what it is for, and a button
        /// for each thing it can do now (all given by the game).
        void BagScreen(Rect safe, float u, float pad, bool left, KoruLabelsDto labels)
        {
            var area = new Rect(safe.x + pad, safe.y + pad, safe.width - pad * 2, safe.height - pad * 2);
            GUI.Box(area, GUIContent.none, panel);
            float bw = Mathf.Min(area.width * 0.4f, u * 5f);
            var close = new Rect(left ? area.x + pad : area.xMax - pad - bw, area.y + pad, bw, u * 1.4f);
            if (GUI.Button(close, labels.close ?? "×", main)) { bagOpen = false; return; }
            GUI.Label(new Rect(left ? close.xMax + pad : area.x + pad * 2, area.y + pad, area.width - bw - pad * 4, u * 1.4f), labels.bag + "  ·  " + labels.coins + " " + state.coins + (state.badges > 0 ? "  ·  " + labels.badges + " " + state.badges : ""), title);
            var entries = state.bag ?? new KoruBagEntryDto[0];
            var view = new Rect(area.x + pad, close.yMax + pad, area.width - pad * 2, area.yMax - close.yMax - pad * 2);
            // The arena badges won, under the things of the bag.
            var badgeList = state.badge_list ?? new string[0];
            float w = view.width - u * 0.6f;
            float row = u * 1.3f;
            // Room for each thing: its name, what it is for, then its buttons.
            float total = entries.Length == 0 ? u * 1.6f : 0f;
            if (badgeList.Length > 0) total += u * 1.0f + badgeList.Length * u * 0.9f;
            // The adventure at a glance, last: the story, the friends, the quests…
            var adventure = state.adventure ?? new string[0];
            if (adventure.Length > 0) total += u * 1.0f + adventure.Length * u * 0.9f;
            // The favours asked by the people met, above: what to bring them.
            var favorList = state.favor_list ?? new string[0];
            if (favorList.Length > 0) total += u * 1.0f + favorList.Length * u * 1.5f + pad;
            string pocket = null;
            foreach (var e in entries)
            {
                if (e.pocket != pocket) { total += u * 1.0f; pocket = e.pocket; }
                int n = e.actions != null ? e.actions.Length : 0;
                total += u * 2.2f + Mathf.Max(1, n) * (row + pad * 0.5f) + pad * 2;
            }
            bagScroll = GUI.BeginScrollView(view, bagScroll, new Rect(0, 0, w, total));
            float y = 0f;
            if (favorList.Length > 0)
            {
                GUI.Label(new Rect(0, y, w, u * 0.9f), labels.favors, title);
                y += u * 1.0f;
                foreach (var f in favorList)
                {
                    GUI.Label(new Rect(pad, y, w - pad, u * 1.4f), "• " + f, text);
                    y += u * 1.5f;
                }
                y += pad;
            }
            if (entries.Length == 0)
            {
                GUI.Label(new Rect(0, y, w, u * 1.5f), labels.bag_empty, text);
                y += u * 1.6f;
            }
            pocket = null;
            foreach (var e in entries)
            {
                if (e.pocket != pocket)
                {
                    GUI.Label(new Rect(0, y, w, u * 0.9f), e.pocket, title);
                    y += u * 1.0f;
                    pocket = e.pocket;
                }
                var actions = e.actions ?? new KoruActionDto[0];
                float h = u * 2.2f + Mathf.Max(1, actions.Length) * (row + pad * 0.5f) + pad;
                var r = new Rect(0, y, w, h);
                GUI.Box(r, GUIContent.none, panel);
                // "Read aloud": its name, how many and what it is for, in the voice.
                bool hearIt = state.settings != null && state.settings.read_aloud && !string.IsNullOrEmpty(e.spoken);
                float hw = hearIt ? Mathf.Min(u * 3.6f, r.width * 0.4f) : 0f;
                GUI.Label(new Rect(r.x + pad + (left && hearIt ? hw + pad : 0f), r.y + pad * 0.5f, r.width - pad * 2 - (hearIt ? hw + pad : 0f), u * 0.9f), e.name + "  × " + e.count, title);
                if (hearIt)
                {
                    var hear = new Rect(left ? r.x + pad : r.xMax - pad - hw, r.y + pad * 0.5f, hw, u * 0.9f);
                    if (GUI.Button(hear, Plain(labels.listen ?? ""), button) && Counts())
                        KoruVoice.Say(new KoruSpeakDto { text = e.spoken, lang = state.speech_lang, rate = state.speech_rate });
                    HoldFill(hear);
                }
                GUI.Label(new Rect(r.x + pad, r.y + u * 0.95f, r.width - pad * 2, u * 1.2f), e.help, small);
                float by = r.y + u * 2.2f;
                if (actions.Length == 0)
                    GUI.Label(new Rect(r.x + pad, by, r.width - pad * 2, row), labels.bag_nothing_now, small);
                for (int i = 0; i < actions.Length; i++)
                {
                    var actRect = new Rect(r.x + pad, by, r.width - pad * 2, row);
                    if (GUI.Button(actRect, Plain(actions[i].label), Fit(button, Plain(actions[i].label), actRect)))
                    {
                        // Selling (or buying back) keeps the bag open: one thing after another.
                        var json = actions[i].command_json;
                        bool keep = json.Contains("\"type\":\"sell\"") || json.Contains("\"type\":\"buy_back\"");
                        GUI.EndScrollView();
                        if (Tap(json) && !keep) bagOpen = false;
                        return;
                    }
                    HoldFill(new Rect(r.x + pad, by, r.width - pad * 2, row));
                    by += row + pad * 0.5f;
                }
                y += h + pad;
            }
            if (badgeList.Length > 0)
            {
                GUI.Label(new Rect(0, y, w, u * 0.9f), labels.badges, title);
                y += u * 1.0f;
                foreach (var b in badgeList)
                {
                    // The font has no emoji: the arena name alone, after a dot.
                    GUI.Label(new Rect(pad, y, w - pad, u * 0.85f), "• " + Plain(b).Trim(), text);
                    y += u * 0.9f;
                }
            }
            if (adventure.Length > 0)
            {
                GUI.Label(new Rect(0, y, w, u * 0.9f), labels.adventure, title);
                y += u * 1.0f;
                foreach (var a in adventure)
                {
                    GUI.Label(new Rect(pad, y, w - pad, u * 0.85f), "• " + Plain(a).Trim(), text);
                    y += u * 0.9f;
                }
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
            // A title before each section of the settings.
            float headHeight = u * 1.3f;
            int heads = 0;
            for (int i = 0; i < rows.Length; i++) if (i == 0 || rows[i].group != rows[i - 1].group) heads++;
            settingsScroll = GUI.BeginScrollView(view, settingsScroll, new Rect(0, 0, w, rows.Length * rowHeight + heads * headHeight));
            float y = 0f;
            string lastGroup = null;
            foreach (var row in rows)
            {
                if (row.group != lastGroup)
                {
                    lastGroup = row.group;
                    GUI.Label(new Rect(0, y, w, headHeight), row.group_name, title);
                    y += headHeight;
                }
                // "Read aloud": its name, its value now and what it does, in the voice.
                bool hearIt = state.settings != null && state.settings.read_aloud && !string.IsNullOrEmpty(row.spoken);
                float hw = hearIt ? Mathf.Min(u * 3.6f, w * 0.4f) : 0f;
                GUI.Label(new Rect(left && hearIt ? hw + pad : 0f, y, w - (hearIt ? hw + pad : 0f), u * 0.8f), row.name, text);
                if (hearIt)
                {
                    var hear = new Rect(left ? 0f : w - hw, y, hw, u * 0.75f);
                    if (GUI.Button(hear, Plain(labels.listen ?? ""), button) && Counts())
                        KoruVoice.Say(new KoruSpeakDto { text = row.spoken, lang = state.speech_lang, rate = state.speech_rate });
                    HoldFill(hear);
                }
                GUI.Label(new Rect(0, y + u * 0.75f, w, u * 0.8f), row.help, small);
                var choices = row.choices ?? new KoruChoiceDto[0];
                if (choices.Length > 6)
                {
                    // Many choices (the 250 characters): the previous one, this one, the next.
                    int now = 0;
                    for (int i = 0; i < choices.Length; i++) if (choices[i].selected) now = i;
                    int before = (now + choices.Length - 1) % choices.Length;
                    int after = (now + 1) % choices.Length;
                    float aw = u * 1.6f;
                    float lw = Mathf.Min(u * 5f, w - aw * 2f - pad * 2f);
                    float x0 = left ? 0f : w - (aw * 2f + lw + pad * 2f);
                    GUI.Button(new Rect(x0 + aw + pad, y + u * 1.7f, lw, u * 1.6f), choices[now].label, main);
                    // The character itself, drawn by Rust, beside its arrows.
                    if (row.key == "character")
                    {
                        var face = Image("person:" + now, 192);
                        float fw = u * 2.2f;
                        float fx = left ? x0 + aw * 2f + lw + pad * 3f : x0 - pad - fw;
                        if (face != null) GUI.DrawTexture(new Rect(fx, y + u * 1.6f, fw, fw), face, ScaleMode.ScaleToFit);
                    }
                    int go = -1;
                    if (GUI.Button(new Rect(x0, y + u * 1.7f, aw, u * 1.6f), "◀", button)) go = before;
                    if (GUI.Button(new Rect(x0 + aw + lw + pad * 2f, y + u * 1.7f, aw, u * 1.6f), "▶", button)) go = after;
                    if (go >= 0)
                    {
                        Play(choices[go].command_json);
                        GUI.EndScrollView();
                        return;
                    }
                    y += rowHeight;
                    continue;
                }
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
            string head = (position > 0 ? position + ". " : "") + c.name + "  " + c.level + "  ·  " + c.element + (c.stowed && state.labels != null ? "  " + state.labels.stowed : "");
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
                    Tap(actions[i].command_json);
                    return true;
                }
                HoldFill(new Rect(bx, r.y + u * 1.65f, bw, u * 1.05f));
                bx += left ? bw + pad * 0.4f : -(bw + pad * 0.4f);
            }
            // "Read aloud": its gauges in words, after its buttons when there is room.
            bool reading = state.settings != null && state.settings.read_aloud && !string.IsNullOrEmpty(c.spoken);
            if (reading && (left ? bx + bw <= r.xMax - pad : bx >= r.x + pad))
            {
                var hear = new Rect(bx, r.y + u * 1.65f, bw, u * 1.05f);
                if (GUI.Button(hear, Plain(state.labels != null ? state.labels.listen : ""), button) && Counts())
                    KoruVoice.Say(new KoruSpeakDto { text = c.spoken, lang = state.speech_lang, rate = state.speech_rate });
                HoldFill(hear);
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
"##;

const SCENE: &str = r##"using System;
using System.Collections.Generic;
using UnityEngine;

namespace Koru
{
    /// The open world in 3D. Rust's director (koru-view, the same as in the browser) decides
    /// everything: where each creature and animal is, the camera, the light of the region,
    /// the effects of a tap, the grass near the player and what a tap on the world means.
    /// This only draws what it lists.
    public sealed class KoruScene : MonoBehaviour
    {
        IntPtr director;
        /// When something last moved, or a finger touched the screen.
        float stirred;

        /// A finger on the screen: pictures at full pace again.
        public void Wake() { stirred = Time.time; }
        Camera view;
        Light sun;
        KoruModelView world;
        KoruModelView grass;
        readonly Dictionary<long, KoruModelView> chunks = new Dictionary<long, KoruModelView>();
        readonly int[] cell = new int[2];
        readonly Dictionary<string, List<KoruModelView>> pools = new Dictionary<string, List<KoruModelView>>();
        readonly Dictionary<string, int> used = new Dictionary<string, int>();
        readonly float[] draw = new float[13];
        readonly float[] lens = new float[8];
        readonly float[] focus = new float[3];
        readonly float[] light = new float[27];

        /// Vibrations (the player's "haptics" setting).
        public bool Haptics = true;

        public void Init(Camera camera)
        {
            view = camera;
            view.clearFlags = CameraClearFlags.SolidColor;
            var lamp = new GameObject("Sun");
            lamp.transform.SetParent(transform, false);
            sun = lamp.AddComponent<Light>();
            sun.type = LightType.Directional;
            sun.shadows = LightShadows.None;
            RenderSettings.fog = false;
            director = KoruNative.koru_director_new();
            world = KoruModelView.FromHandle(KoruNative.koru_view_valley(), "Valley", transform, false, false);
        }

        void OnDestroy()
        {
            if (director != IntPtr.Zero)
            {
                KoruNative.koru_director_free(director);
                director = IntPtr.Zero;
            }
        }

        /// Shows the game as it is now, with the effects of its last command.
        public void Show(KoruClient client)
        {
            if (director != IntPtr.Zero) KoruNative.koru_director_show(director, client.Handle, Time.timeAsDouble);
        }

        /// Vibrates when an effect asks for it and the player allows it.
        public void Feel(KoruEffectDto[] effects)
        {
#if UNITY_ANDROID || UNITY_IOS
            if (!Haptics || effects == null) return;
            foreach (var e in effects)
            {
                if (e.haptic)
                {
                    Handheld.Vibrate();
                    return;
                }
            }
#endif
        }

        /// What a tap at (x, y), in pixels from the top left, means: commands to try in
        /// order until the game plays one.
        public string[] Tap(float x, float y)
        {
            if (director == IntPtr.Zero) return new string[0];
            string json = KoruNative.Take(KoruNative.koru_director_tap(director, x, y, Screen.width, Screen.height));
            if (string.IsNullOrEmpty(json)) return new string[0];
            var tap = JsonUtility.FromJson<KoruTapDto>("{\"list\":" + json + "}");
            return tap != null && tap.list != null ? tap.list : new string[0];
        }

        /// A step with the joystick (x, y from -1 to 1, right and up): the command to play,
        /// or null.
        public string Steer(float x, float y)
        {
            if (director == IntPtr.Zero) return null;
            return KoruNative.Take(KoruNative.koru_director_steer(director, x, y));
        }

        /// The joystick as it is held now (0, 0 when let go): the character walks every
        /// frame.
        public void Drive(float x, float y)
        {
            if (director != IntPtr.Zero) KoruNative.koru_director_drive(director, x, y);
        }

        /// When the joystick is let go: the command telling the game where the character
        /// stops, or null.
        public string Settle()
        {
            if (director == IntPtr.Zero) return null;
            return KoruNative.Take(KoruNative.koru_director_settle(director));
        }

        /// A touch on the little map (u, v from -1 to 1, right and down; the map turned by
        /// `turn` degrees): the character walks there on its own. False off the round map.
        public bool HeadForMap(float u, float v, float turn, float radius)
        {
            Wake();
            return director != IntPtr.Zero && KoruNative.koru_director_head_for_map(director, u, v, turn, radius);
        }

        /// Walks on its own to a place of the map (metres east and north).
        public void HeadFor(float east, float north)
        {
            Wake();
            if (director != IntPtr.Zero) KoruNative.koru_director_head_for(director, east, north);
        }

        /// Forgets the place of the little map (the joystick takes over).
        public void StopHeading()
        {
            if (director != IntPtr.Zero) KoruNative.koru_director_stop_heading(director);
        }

        readonly float[] guide = new float[2];

        /// The joystick to the place of the little map (zero once there). False when it
        /// goes nowhere.
        public bool Guide(out Vector2 stick)
        {
            stick = Vector2.zero;
            if (director == IntPtr.Zero || !KoruNative.koru_director_guide(director, guide)) return false;
            stick = new Vector2(guide[0], guide[1]);
            return true;
        }

        /// Turns the camera around the character (a drag across the world).
        public void Orbit(float degrees)
        {
            if (director != IntPtr.Zero) KoruNative.koru_director_orbit(director, degrees);
        }

        /// Tilts the camera (a drag up or down the world): more looks down from higher.
        public void Tilt(float degrees)
        {
            if (director != IntPtr.Zero) KoruNative.koru_director_tilt(director, degrees);
        }

        /// Brings the camera closer (below 1) or further (above 1).
        public void Zoom(float factor)
        {
            if (director != IntPtr.Zero) KoruNative.koru_director_zoom(director, factor);
        }

        static Color C(float[] e, int i)
        {
            return new Color(e[i], e[i + 1], e[i + 2], 1f);
        }

        /// The light of the region: sky, fog, sun, light from the sky and from the ground.
        void Environment(float[] e)
        {
            view.backgroundColor = C(e, 3);
            Shader.SetGlobalColor("_KoruFog", C(e, 6));
            Shader.SetGlobalVector("_KoruFogRange", new Vector4(e[9], e[10], 0f, 0f));
            var direction = new Vector3(e[11], e[12], e[13]);
            if (direction.sqrMagnitude > 0f) sun.transform.rotation = Quaternion.LookRotation(direction);
            sun.color = C(e, 14);
            Shader.SetGlobalVector("_KoruSunDir", direction.normalized);
            Shader.SetGlobalColor("_KoruSun", C(e, 14));
            var ambient = C(e, 17);
            var top = C(e, 0);
            Shader.SetGlobalColor("_KoruSky", new Color((ambient.r + top.r) * 0.55f, (ambient.g + top.g) * 0.55f, (ambient.b + top.b) * 0.55f));
            Shader.SetGlobalColor("_KoruGround", new Color(ambient.r * 0.5f + 0.06f, ambient.g * 0.55f + 0.08f, ambient.b * 0.4f + 0.03f));
        }

        static long Key(int x, int z)
        {
            return ((long)x << 32) ^ (uint)z;
        }

        /// A model of this key for this frame: one from the pool, or a new one.
        KoruModelView Take(string key, bool creature, bool far)
        {
            List<KoruModelView> pool;
            if (!pools.TryGetValue(key, out pool))
            {
                pool = new List<KoruModelView>();
                pools[key] = pool;
            }
            int n;
            used.TryGetValue(key, out n);
            used[key] = n + 1;
            if (n < pool.Count)
            {
                var kept = pool[n];
                if (kept != null && !kept.Root.activeSelf) kept.Root.SetActive(true);
                return kept;
            }
            var made = KoruModelView.Model(key, transform, creature, far);
            pool.Add(made);
            return made;
        }

        void Update()
        {
            if (director == IntPtr.Zero) return;
            double now = Time.timeAsDouble;
            float dt = Mathf.Min(Time.deltaTime, 0.1f);
            float aspect = Screen.height > 0 ? (float)Screen.width / Screen.height : 1f;
            KoruNative.koru_director_step(director, now, dt, aspect);
            bool calm = KoruNative.koru_director_calm(director);
            // 30 pictures a second while something moves or a finger is down, 15 just
            // after, 10 once all is still for a few seconds: the phone stays cool.
            if (KoruNative.koru_director_busy(director)) stirred = Time.time;
            Application.targetFrameRate = Time.time - stirred < 0.5f ? 30 : Time.time - stirred < 4f ? 15 : 10;
            // The grass sways in the wind, unless motions are reduced.
            Shader.SetGlobalFloat("_KoruWind", calm ? 0f : 1f);
            KoruNative.koru_director_environment(director, light);
            Environment(light);
            KoruNative.koru_director_camera(director, lens);
            var eye = new Vector3(lens[0], lens[1], lens[2]);
            var target = new Vector3(lens[3], lens[4], lens[5]);
            view.transform.position = eye;
            if ((target - eye).sqrMagnitude > 0f) view.transform.rotation = Quaternion.LookRotation(target - eye);
            view.fieldOfView = lens[6];
            // Nothing beyond the fog: lighter scenery draws less.
            view.farClipPlane = lens[7];
            // The props between the camera and the character open around the line of sight.
            Shader.SetGlobalVector("_KoruFocus", KoruNative.koru_director_focus(director, focus)
                ? new Vector4(focus[0], focus[1], focus[2], 1f) : new Vector4(0f, 0f, 0f, 0f));

            // The endless land comes and goes by chunks, as the director says.
            while (KoruNative.koru_director_chunk_drop(director, cell))
            {
                long key = Key(cell[0], cell[1]);
                KoruModelView old;
                if (chunks.TryGetValue(key, out old))
                {
                    if (old != null) old.Destroy();
                    chunks.Remove(key);
                }
            }
            while (KoruNative.koru_director_chunk_load(director, cell))
            {
                long key = Key(cell[0], cell[1]);
                if (chunks.ContainsKey(key)) continue;
                chunks[key] = KoruModelView.FromHandle(KoruNative.koru_view_chunk(cell[0], cell[1]), "Chunk " + cell[0] + " " + cell[1], transform, false, false);
            }

            float t = (float)(now % 100000.0);
            if (world != null) world.Animate(t, calm);
            foreach (var c in chunks.Values)
            {
                if (c != null) c.Animate(t, calm);
            }
            IntPtr fresh = KoruNative.koru_director_grass(director);
            if (fresh != IntPtr.Zero)
            {
                if (grass != null) grass.Destroy();
                grass = KoruModelView.FromHandle(fresh, "Grass", transform, false, false);
            }

            // Everything else: the sky, the creatures, the animals, items and effects.
            used.Clear();
            uint count = KoruNative.koru_director_draw_count(director);
            for (uint i = 0; i < count; i++)
            {
                string key = KoruNative.Peek(KoruNative.koru_director_draw(director, i, draw));
                if (string.IsNullOrEmpty(key)) continue;
                var v = Take(key, draw[11] > 0.5f, draw[12] > 0.5f);
                if (v == null) continue;
                var root = v.Root.transform;
                root.localPosition = new Vector3(draw[0], draw[1], draw[2]);
                root.localRotation = Quaternion.Euler(draw[3], draw[4], draw[5]);
                root.localScale = Vector3.one * draw[6];
                KoruModelView.Pose(v.Body, Vector3.zero, (uint)draw[9], 0f, 1f, draw[10], false);
                v.Animate(draw[7], calm, draw[8]);
            }
            // What is not drawn this frame waits, hidden, in its pool.
            foreach (var pair in pools)
            {
                int n;
                used.TryGetValue(pair.Key, out n);
                for (int k = n; k < pair.Value.Count; k++)
                {
                    var v = pair.Value[k];
                    if (v != null && v.Root.activeSelf) v.Root.SetActive(false);
                }
            }
        }
    }
    /// "Read aloud": hands the sentence the game chose (KoruSpeakDto) to the phone's own
    /// voice. Platform glue only: what to say, in which language and how fast come from
    /// the game logic. Android: TextToSpeech; iOS: AVSpeechSynthesizer (KoruSpeech.mm).
    public static class KoruVoice
    {
        /// Whether the voice is naming a button (scanning), not telling what happened.
        static bool announcing;
#if UNITY_IOS && !UNITY_EDITOR
        [System.Runtime.InteropServices.DllImport("__Internal")]
        static extern void KoruSpeak(string text, string lang, float rate);
        [System.Runtime.InteropServices.DllImport("__Internal")]
        [return: System.Runtime.InteropServices.MarshalAs(System.Runtime.InteropServices.UnmanagedType.I1)]
        static extern bool KoruSpeaking();
#endif
#if UNITY_ANDROID && !UNITY_EDITOR
        static AndroidJavaObject tts;
        static volatile bool ready;
        static string waiting;

        /// Told by Android when the voice is ready.
        sealed class Ready : AndroidJavaProxy
        {
            public Ready() : base("android.speech.tts.TextToSpeech$OnInitListener") { }
            public void onInit(int status) { ready = status == 0; }
        }

        static bool Start()
        {
            if (tts == null)
            {
                var player = new AndroidJavaClass("com.unity3d.player.UnityPlayer");
                var activity = player.GetStatic<AndroidJavaObject>("currentActivity");
                tts = new AndroidJavaObject("android.speech.tts.TextToSpeech", activity, new Ready());
            }
            return ready;
        }
#endif

        /// Says what happened, cutting off what was still being said.
        public static void Say(KoruSpeakDto s)
        {
            if (s == null || string.IsNullOrEmpty(s.text)) return;
#if UNITY_ANDROID && !UNITY_EDITOR
            if (!Start())
            {
                // The voice is still starting: this sentence is said with the next one.
                waiting = waiting == null ? s.text : waiting + " " + s.text;
                return;
            }
            string text = waiting == null ? s.text : waiting + " " + s.text;
            waiting = null;
            Speak(text, s.lang, s.rate);
#else
            Speak(s.text, s.lang, s.rate);
#endif
            announcing = false;
        }

        /// Names the button lit while scanning, unless the voice is still telling what
        /// happened (that matters more). False when it stayed quiet, to try again later.
        public static bool Announce(string text, string lang, float rate)
        {
            if (string.IsNullOrEmpty(text)) return true;
#if UNITY_IOS && !UNITY_EDITOR
            if (KoruSpeaking() && !announcing) return false;
#elif UNITY_ANDROID && !UNITY_EDITOR
            if (!Start() || (tts.Call<bool>("isSpeaking") && !announcing)) return false;
#endif
            Speak(text, lang, rate);
            announcing = true;
            return true;
        }

        static void Speak(string text, string lang, float rate)
        {
#if UNITY_IOS && !UNITY_EDITOR
            KoruSpeak(text, lang, rate);
#elif UNITY_ANDROID && !UNITY_EDITOR
            var locale = new AndroidJavaClass("java.util.Locale").CallStatic<AndroidJavaObject>("forLanguageTag", lang);
            tts.Call<int>("setLanguage", locale);
            tts.Call<int>("setSpeechRate", rate);
            // QUEUE_FLUSH (0): what was still being said stops.
            tts.Call<int>("speak", text, 0, new AndroidJavaObject("android.os.Bundle"), "koru");
#endif
        }
    }
}
"##;

const SHADER: &str = r##"// The shading of KORU, the same as the WebGL renderer and the previews (the style of each
// part comes from Rust: koru_view_part_style): linear colours,
// light from the sky and the ground, a soft toon sun, a glossy highlight (_Gloss), a rim
// light, glowing colours (vertex alpha 0), the fog of the place, a filmic tone curve, and
// a dark outline (_Outline, in metres) drawn from the back of a slightly bigger hull, and
// grass swaying in the wind (_KoruWind).
Shader "Koru/Toon"
{
    Properties
    {
        _MainTex ("Texture (the characters)", 2D) = "white" {}
        _Gloss ("Gloss", Float) = 0
        _Outline ("Outline", Float) = 0
        _Fog ("Fog", Float) = 1
        _Near ("Near fade", Float) = 0
        _Detail ("Pattern", Float) = 0
        [Enum(Off, 0, On, 1)] _ZWrite ("Depth write", Float) = 1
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
        float _Fog;
        float _Near;
        float4 _KoruFocus;
        float _Detail;
        float _KoruWind;
        sampler2D _MainTex;

        // The texture's colour, linear (Unity decodes sRGB textures in a linear project).
        float3 Texel(float2 uv)
        {
            float3 t = tex2D(_MainTex, uv).rgb;
            #ifdef UNITY_COLORSPACE_GAMMA
            return GammaToLinearSpace(t);
            #else
            return t;
            #endif
        }

        struct appdata
        {
            float4 vertex : POSITION;
            float3 normal : NORMAL;
            float4 color : COLOR;
            float2 uv : TEXCOORD0;
        };

        struct v2f
        {
            float4 pos : SV_POSITION;
            float3 normal : TEXCOORD0;
            float3 world : TEXCOORD1;
            float4 color : COLOR;
            float2 uv : TEXCOORD2;
        };

        float3 Lin(float3 c)
        {
            #ifdef UNITY_COLORSPACE_GAMMA
            return GammaToLinearSpace(c);
            #else
            return c;
            #endif
        }

        float Hash(float2 p)
        {
            return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453);
        }

        float Noise(float2 p)
        {
            float2 i = floor(p);
            float2 f = frac(p);
            f = f * f * (3 - 2 * f);
            return lerp(lerp(Hash(i), Hash(i + float2(1, 0)), f.x),
                        lerp(Hash(i + float2(0, 1)), Hash(i + float2(1, 1)), f.x), f.y);
        }

        float3 Finish(float3 rgb, float3 world)
        {
            float d = distance(_WorldSpaceCameraPos, world);
            float fog = saturate((d - _KoruFogRange.x) / max(_KoruFogRange.y - _KoruFogRange.x, 0.01)) * _Fog;
            rgb = lerp(rgb, Lin(_KoruFog.rgb), fog);
            rgb = saturate((rgb * (2.51 * rgb + 0.03)) / (rgb * (2.43 * rgb + 0.59) + 0.14));
            float luma = dot(rgb, float3(0.299, 0.587, 0.114));
            rgb = saturate(lerp(luma.xxx, rgb, 1.2));
            #ifdef UNITY_COLORSPACE_GAMMA
            rgb = LinearToGammaSpace(rgb);
            #endif
            return rgb;
        }

        // Props right in front of the camera fade away, and those between the camera and
        // the character open around the line of sight: a tree never hides it.
        void SeeThrough(float3 world, float4 pos)
        {
            float2 pixel = floor(pos.xy);
            float pattern = frac(sin(dot(pixel, float2(12.9898, 78.233))) * 43758.5453);
            float dist = distance(_WorldSpaceCameraPos, world);
            if (dist < _Near) clip((dist - _Near * 0.4) / (_Near * 0.6) - pattern);
            if (_Near > 0 && _KoruFocus.w > 0)
            {
                float3 seg = _KoruFocus.xyz - _WorldSpaceCameraPos;
                float len = max(length(seg), 1e-3);
                float along = dot(world - _WorldSpaceCameraPos, seg) / len;
                float off = distance(world, _WorldSpaceCameraPos + seg * saturate(along / len));
                // Open in front of the character, never at it or behind it.
                clip(max(smoothstep(0.45, 1.0, off / 1.7), 1 - smoothstep(0.25, 0.6, len - along)) - pattern);
            }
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
                o.uv = v.uv;
                return o;
            }

            fixed4 frag(v2f i) : SV_Target
            {
                clip(_Outline - 0.0001);
                SeeThrough(i.world, i.pos);
                float3 base = GammaToLinearSpace(i.color.rgb);
                return fixed4(Finish(base * 0.12 + float3(0.008, 0.012, 0.02), i.world), 1);
            }
            ENDCG
        }

        Pass
        {
            Cull Off
            ZWrite [_ZWrite]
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
                o.uv = v.uv;
                return o;
            }

            fixed4 frag(v2f i) : SV_Target
            {
                SeeThrough(i.world, i.pos);
                float dist = distance(_WorldSpaceCameraPos, i.world);
                float3 n = normalize(i.normal);
                float3 v = normalize(_WorldSpaceCameraPos - i.world);
                if (dot(n, v) < 0) n = -n;
                // Vertex colours are sRGB in every colour space; the texture is white for
                // everything but the characters.
                float3 base = GammaToLinearSpace(i.color.rgb) * Texel(i.uv);
                float2 q = i.world.xz;
                if (_Detail > 1.5)
                {
                    // Water: ripples drifting with the current, and glints of light.
                    float t = _Time.y;
                    float r1 = Noise(q * 0.9 + float2(t * 0.35, t * 0.6));
                    float r2 = Noise(q * 2.7 - float2(t * 0.5, t * 0.2));
                    base *= 0.85 + r1 * 0.2 + r2 * 0.12;
                    base += float3(0.5, 0.6, 0.65) * smoothstep(0.82, 0.95, r1 * 0.6 + r2 * 0.4);
                }
                else if (_Detail > 0.5)
                {
                    // The land up close: patches, sun-dried spots and fine grain.
                    float n1 = Noise(q * 0.31);
                    float n2 = Noise(q * 1.3 + 17);
                    float n3 = Noise(q * 5.1 + 41);
                    float close = 1 - smoothstep(14, 40, dist);
                    base *= 1 + (n1 - 0.5) * 0.3 + ((n2 - 0.5) * 0.22 + (n3 - 0.5) * 0.18) * close;
                    base = lerp(base, base * float3(1.18, 1.08, 0.7), smoothstep(0.6, 0.85, n1) * 0.55);
                }
                float3 l = -_KoruSunDir.xyz;
                float ndl = dot(n, l);
                float diff = smoothstep(-0.2, 0.25, ndl) * 0.72 + smoothstep(0.45, 0.7, ndl) * 0.28;
                float3 hemi = lerp(Lin(_KoruGround.rgb), Lin(_KoruSky.rgb), n.y * 0.5 + 0.5);
                float3 h = normalize(l + v);
                // A crisp highlight and a soft sheen, like a glazed figurine.
                float ndh = max(dot(n, h), 0);
                float spec = (smoothstep(0.6, 0.78, pow(ndh, 40)) * 0.8 + pow(ndh, 8) * 0.25) * _Gloss;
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
using System.IO;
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

        // The save file: a damaged one is kept aside and a new game starts; each save is
        // written in one go, nothing left beside.
        string dir = Path.Combine(Path.GetTempPath(), "koru-save-test-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(dir);
        string path = Path.Combine(dir, "koru-save.json");
        File.WriteAllText(path, "{oops");
        using (var fresh = KoruSaveFile.Open(path, 7, "fr"))
        {
            string[] kept = Directory.GetFiles(dir, "koru-save-kept-*.json");
            if (kept.Length != 1 || File.ReadAllText(kept[0]) != "{oops") return Fail("the damaged save was not kept aside");
            if (!fresh.State().Contains("Le campement")) return Fail("no new game after a damaged save");
            fresh.Apply("{\"type\":\"go\",\"to\":\"Meadow\"}");
            KoruSaveFile.Write(path, fresh.Save());
            KoruSaveFile.Write(path, fresh.Save());
            if (File.Exists(path + ".next")) return Fail("a save was left beside");
        }
        using (var back = KoruSaveFile.Open(path, 0, "fr"))
        {
            if (!back.State().Contains("La prairie")) return Fail("the save written in one go: " + back.State());
        }
        // The app closed between the two steps: the save written beside is taken.
        File.Move(path, path + ".next");
        using (var after = KoruSaveFile.Open(path, 0, "fr"))
        {
            if (!after.State().Contains("La prairie")) return Fail("the save left beside was not taken");
        }
        Directory.Delete(dir, true);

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

        // The open world, as the Unity scene drives it: the director, its draws, a tap.
        int draws = 0;
        using (var game = new KoruClient(9, null, "fr"))
        {
            IntPtr director = KoruNative.koru_director_new();
            KoruNative.koru_director_show(director, game.Handle, 0.0);
            for (int i = 1; i <= 20; i++) KoruNative.koru_director_step(director, i * 0.1, 0.1f, 0.6f);
            var lens = new float[8];
            KoruNative.koru_director_camera(director, lens);
            if (lens[6] < 50f || lens[7] < 60f) return Fail("camera");
            var light = new float[27];
            KoruNative.koru_director_environment(director, light);
            if (light[10] <= light[9]) return Fail("light");
            var draw = new float[13];
            var style = new float[5];
            draws = (int)KoruNative.koru_director_draw_count(director);
            for (uint i = 0; i < draws; i++)
            {
                string key = KoruNative.Peek(KoruNative.koru_director_draw(director, i, draw));
                IntPtr model = KoruNative.koru_view_model(KoruNative.Utf8(key));
                if (model == IntPtr.Zero) return Fail("model " + key);
                if (!KoruNative.koru_view_part_style(model, 0, draw[11] > 0.5f, style)) return Fail("style " + key);
                KoruNative.koru_view_free(model);
            }
            IntPtr grass = KoruNative.koru_director_grass(director);
            if (grass == IntPtr.Zero) return Fail("grass");
            KoruNative.koru_view_free(grass);
            string tap = KoruNative.Take(KoruNative.koru_director_tap(director, 195f, 560f, 390f, 640f));
            if (tap == null || !tap.Contains("walk")) return Fail("tap: " + tap);
            string step = KoruNative.Take(KoruNative.koru_director_steer(director, 0f, 1f));
            if (step == null || !step.Contains("walk")) return Fail("steer: " + step);
            var guide = new float[2];
            if (!KoruNative.koru_director_head_for_map(director, 0f, -0.5f, 0f, 160f)) return Fail("map touch");
            if (!KoruNative.koru_director_guide(director, guide) || guide[0] * guide[0] + guide[1] * guide[1] < 0.5f) return Fail("guide");
            KoruNative.koru_director_stop_heading(director);
            if (KoruNative.koru_director_guide(director, guide)) return Fail("stop heading");
            IntPtr valley = KoruNative.koru_view_valley();
            if (KoruNative.koru_view_part_count(valley) < 10) return Fail("valley");
            KoruNative.koru_view_free(valley);
            var cell = new int[2];
            // The chunk the director asks for next (or the one under the camp).
            if (!KoruNative.koru_director_chunk_load(director, cell)) { cell[0] = 0; cell[1] = 0; }
            IntPtr chunk = KoruNative.koru_view_chunk(cell[0], cell[1]);
            if (KoruNative.koru_view_part_count(chunk) < 1) return Fail("chunk");
            KoruNative.koru_view_free(chunk);
            KoruNative.koru_director_free(director);
        }

        Console.WriteLine("KORU interop: ok (Rust ⇄ C#), " + parts + " parts and " + vertices + " vertices at the lake, " + draws + " things drawn in the open world");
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

const STUBS: &str = r##"// A minimal copy of the Unity API that the generated scripts use, with Unity's own names
// and signatures, so that the CI can compile those scripts with .NET without Unity.
// Nothing here runs in the game.
using System;

namespace UnityEngine.Rendering
{
    public enum ShadowCastingMode { Off, On, TwoSided, ShadowsOnly }
    public enum IndexFormat { UInt16, UInt32 }
}

namespace UnityEngine
{
    public class Object
    {
        public string name;
        public static void Destroy(Object obj) { }
        public static void DontDestroyOnLoad(Object target) { }
        public static T FindAnyObjectByType<T>() where T : Object { return null; }
    }

    public class Component : Object
    {
        public Transform transform { get { return null; } }
        public GameObject gameObject { get { return null; } }
        public string tag { get; set; }
        public T GetComponent<T>() { return default(T); }
    }

    public class Behaviour : Component { public bool enabled { get; set; } }
    public class MonoBehaviour : Behaviour { }

    public sealed class GameObject : Object
    {
        public GameObject() { }
        public GameObject(string name) { }
        public Transform transform { get { return null; } }
        public string tag { get; set; }
        public bool activeSelf { get { return true; } }
        public void SetActive(bool value) { }
        public T AddComponent<T>() where T : Component { return null; }
        public T GetComponent<T>() { return default(T); }
    }

    public class Transform : Component
    {
        public Vector3 position { get; set; }
        public Quaternion rotation { get; set; }
        public Vector3 localPosition { get; set; }
        public Quaternion localRotation { get; set; }
        public Vector3 localScale { get; set; }
        public void SetParent(Transform parent) { }
        public void SetParent(Transform parent, bool worldPositionStays) { }
        public void LookAt(Vector3 worldPosition) { }
        public Vector3 forward { get { return new Vector3(0, 0, 1); } }
    }

    public struct Vector2
    {
        public float x, y;
        public Vector2(float x, float y) { this.x = x; this.y = y; }
        public float magnitude { get { return (float)Math.Sqrt(x * x + y * y); } }
        public Vector2 normalized { get { return this; } }
        public static Vector2 zero { get { return new Vector2(0, 0); } }
        public static Vector2 operator /(Vector2 a, float d) { return new Vector2(a.x / d, a.y / d); }
        public static Vector2 operator -(Vector2 a, Vector2 b) { return new Vector2(a.x - b.x, a.y - b.y); }
        public static Vector2 operator +(Vector2 a, Vector2 b) { return new Vector2(a.x + b.x, a.y + b.y); }
        public static Vector2 operator *(Vector2 a, float d) { return new Vector2(a.x * d, a.y * d); }
    }

    public struct Vector3
    {
        public float x, y, z;
        public Vector3(float x, float y, float z) { this.x = x; this.y = y; this.z = z; }
        public static Vector3 zero { get { return new Vector3(0, 0, 0); } }
        public static Vector3 one { get { return new Vector3(1, 1, 1); } }
        public float sqrMagnitude { get { return x * x + y * y + z * z; } }
        public float magnitude { get { return (float)Math.Sqrt(sqrMagnitude); } }
        public Vector3 normalized { get { return this; } }
        public static Vector3 Lerp(Vector3 a, Vector3 b, float t) { return a; }
        public static Vector3 operator +(Vector3 a, Vector3 b) { return new Vector3(a.x + b.x, a.y + b.y, a.z + b.z); }
        public static Vector3 operator -(Vector3 a, Vector3 b) { return new Vector3(a.x - b.x, a.y - b.y, a.z - b.z); }
        public static Vector3 operator *(Vector3 a, float d) { return new Vector3(a.x * d, a.y * d, a.z * d); }
        public static Vector3 operator *(float d, Vector3 a) { return a * d; }
        public static implicit operator Vector4(Vector3 v) { return new Vector4(v.x, v.y, v.z, 0); }
    }

    public struct Vector4
    {
        public float x, y, z, w;
        public Vector4(float x, float y, float z, float w) { this.x = x; this.y = y; this.z = z; this.w = w; }
    }

    public struct Quaternion
    {
        public static Quaternion identity { get { return new Quaternion(); } }
        public static Quaternion Euler(float x, float y, float z) { return new Quaternion(); }
        public static Quaternion LookRotation(Vector3 forward) { return new Quaternion(); }
        public static Quaternion Slerp(Quaternion a, Quaternion b, float t) { return a; }
    }

    public struct Color
    {
        public float r, g, b, a;
        public Color(float r, float g, float b) { this.r = r; this.g = g; this.b = b; a = 1; }
        public Color(float r, float g, float b, float a) { this.r = r; this.g = g; this.b = b; this.a = a; }
        public static Color white { get { return new Color(1, 1, 1); } }
        public static Color black { get { return new Color(0, 0, 0); } }
    }

    public struct Rect
    {
        public float x { get; set; }
        public float y { get; set; }
        public float width { get; set; }
        public float height { get; set; }
        public Rect(float x, float y, float width, float height) { this.x = x; this.y = y; this.width = width; this.height = height; }
        public float xMin { get { return x; } }
        public float yMin { get { return y; } }
        public float xMax { get { return x + width; } }
        public float yMax { get { return y + height; } }
        public bool Contains(Vector2 point) { return false; }
        public Vector2 center { get { return new Vector2(x + width / 2, y + height / 2); } }
    }

    public class RectOffset
    {
        public RectOffset() { }
        public RectOffset(int left, int right, int top, int bottom) { }
    }

    public enum TextureFormat { RGBA32 }
    public enum FilterMode { Point, Bilinear, Trilinear }
    public enum TextureWrapMode { Repeat, Clamp }
    public enum ScaleMode { StretchToFill, ScaleAndCrop, ScaleToFit }
    public enum TextAnchor { UpperLeft, UpperCenter, UpperRight, MiddleLeft, MiddleCenter, MiddleRight, LowerLeft, LowerCenter, LowerRight }
    public enum FontStyle { Normal, Bold, Italic, BoldAndItalic }
    public enum SystemLanguage { English, French, Spanish, Unknown }
    public enum CameraClearFlags { Skybox, SolidColor, Depth, Nothing }
    public enum LightType { Spot, Directional, Point }
    public enum LightShadows { None, Hard, Soft }
    public enum EventType { MouseDown, MouseUp, MouseDrag, KeyDown, KeyUp, ScrollWheel, Repaint, Layout, Used }
    public enum KeyCode { None = 0, Return = 13, Escape = 27, Space = 32, KeypadEnter = 271 }
    public enum RuntimeInitializeLoadType { AfterSceneLoad, BeforeSceneLoad }

    [AttributeUsage(AttributeTargets.Method)]
    public sealed class RuntimeInitializeOnLoadMethodAttribute : Attribute
    {
        public RuntimeInitializeOnLoadMethodAttribute(RuntimeInitializeLoadType loadType) { }
    }

    public class Texture : Object { }

    public sealed class Texture2D : Texture
    {
        public Texture2D(int width, int height, TextureFormat textureFormat, bool mipChain) { }
        public FilterMode filterMode { get; set; }
        public TextureWrapMode wrapMode { get; set; }
        public void LoadRawTextureData(byte[] data) { }
        public bool LoadImage(byte[] data) { return true; }
        public void Apply() { }
    }

    public sealed class GUIStyleState
    {
        public Texture2D background { get; set; }
        public Color textColor { get; set; }
    }

    public sealed class GUIStyle
    {
        public GUIStyle() { }
        public GUIStyle(GUIStyle other) { }
        public int fontSize { get; set; }
        public bool wordWrap { get; set; }
        public TextAnchor alignment { get; set; }
        public RectOffset padding { get; set; }
        public RectOffset border { get; set; }
        public FontStyle fontStyle { get; set; }
        public GUIStyleState normal { get; set; }
        public GUIStyleState hover { get; set; }
        public GUIStyleState active { get; set; }
        public float CalcHeight(GUIContent content, float width) { return 0f; }
    }

    public sealed class GUISkin : Object
    {
        public GUIStyle button { get; set; }
        public GUIStyle label { get; set; }
    }

    public class GUIContent
    {
        public static GUIContent none = new GUIContent();
        public GUIContent() { }
        public GUIContent(string text) { }
        public GUIContent(string text, string tooltip) { }
    }

    public static class GUI
    {
        public static GUISkin skin { get; set; }
        public static void Label(Rect position, string text, GUIStyle style) { }
        public static bool Button(Rect position, string text, GUIStyle style) { return false; }
        public static bool Button(Rect position, GUIContent content, GUIStyle style) { return false; }
        public static void Box(Rect position, GUIContent content, GUIStyle style) { }
        public static void DrawTexture(Rect position, Texture image, ScaleMode scaleMode) { }
        public static Vector2 BeginScrollView(Rect position, Vector2 scrollPosition, Rect viewRect) { return scrollPosition; }
        public static void EndScrollView() { }
    }

    public sealed class Event
    {
        public static Event current { get; set; }
        public EventType type { get; set; }
        public int button { get; set; }
        public Vector2 mousePosition { get; set; }
        public Vector2 delta { get; set; }
        public KeyCode keyCode { get; set; }
        public void Use() { }
    }

    public static class Screen
    {
        public static int width { get { return 0; } }
        public static int height { get { return 0; } }
        public static Rect safeArea { get { return new Rect(); } }
    }

    public static class Time
    {
        public static float time { get { return 0; } }
        public static float deltaTime { get { return 0; } }
        public static float unscaledDeltaTime { get { return 0; } }
        public static float unscaledTime { get { return 0; } }
        public static double timeAsDouble { get { return 0; } }
    }

    public static class Mathf
    {
        public const float PI = 3.14159265f;
        public static float Min(float a, float b) { return a < b ? a : b; }
        public static int Min(int a, int b) { return a < b ? a : b; }
        public static float Max(float a, float b) { return a > b ? a : b; }
        public static int Max(int a, int b) { return a > b ? a : b; }
        public static float Clamp(float value, float min, float max) { return value; }
        public static int Clamp(int value, int min, int max) { return value; }
        public static float Clamp01(float value) { return value; }
        public static int RoundToInt(float f) { return (int)f; }
        public static int FloorToInt(float f) { return (int)f; }
        public static bool Approximately(float a, float b) { return a == b; }
        public static float Lerp(float a, float b, float t) { return a; }
        public static float Exp(float power) { return power; }
        public static float Abs(float f) { return f; }
        public const float Rad2Deg = 57.29578f;
        public static float Atan2(float y, float x) { return (float)Math.Atan2(y, x); }
        public static float DeltaAngle(float current, float target) { return target - current; }
        public static float Sin(float f) { return f; }
        public static float Cos(float f) { return f; }
        public static float Repeat(float t, float length) { return t; }
        public static float Pow(float f, float p) { return f; }
    }

    public sealed class Camera : Behaviour
    {
        public static Camera main { get { return null; } }
        public CameraClearFlags clearFlags { get; set; }
        public Color backgroundColor { get; set; }
        public float fieldOfView { get; set; }
        public float nearClipPlane { get; set; }
        public float farClipPlane { get; set; }
    }

    public sealed class Light : Behaviour
    {
        public LightType type { get; set; }
        public LightShadows shadows { get; set; }
        public Color color { get; set; }
    }

    public static class RenderSettings
    {
        public static bool fog { get; set; }
    }

    public sealed class Shader : Object
    {
        public static Shader Find(string name) { return null; }
        public static void SetGlobalColor(string name, Color value) { }
        public static void SetGlobalVector(string name, Vector4 value) { }
        public static void SetGlobalFloat(string name, float value) { }
    }

    public class Material : Object
    {
        public Material(Shader shader) { }
        public Material(Material source) { }
        public int renderQueue { get; set; }
        public Texture mainTexture { get; set; }
        public void SetFloat(string name, float value) { }
    }

    public sealed class Mesh : Object
    {
        public Rendering.IndexFormat indexFormat { get; set; }
        public Vector3[] vertices { get; set; }
        public Vector3[] normals { get; set; }
        public Color[] colors { get; set; }
        public Vector2[] uv { get; set; }
        public int[] triangles { get; set; }
        public void RecalculateBounds() { }
    }

    public sealed class MeshFilter : Component
    {
        public Mesh sharedMesh { get; set; }
    }

    public class Renderer : Component
    {
        public Material sharedMaterial { get; set; }
        public Rendering.ShadowCastingMode shadowCastingMode { get; set; }
        public bool receiveShadows { get; set; }
    }

    public sealed class MeshRenderer : Renderer { }

    public struct LOD
    {
        public LOD(float screenRelativeTransitionHeight, Renderer[] renderers) { }
    }

    public sealed class LODGroup : Component
    {
        public void SetLODs(LOD[] lods) { }
        public void RecalculateBounds() { }
    }

    public static class QualitySettings
    {
        public static int vSyncCount { get; set; }
    }

    public static class Application
    {
        public static int targetFrameRate { get; set; }
        public static SystemLanguage systemLanguage { get { return SystemLanguage.English; } }
        public static string persistentDataPath { get { return ""; } }
    }

    public static class Debug
    {
        public static void Log(object message) { }
        public static void LogWarning(object message) { }
    }

    public static class JsonUtility
    {
        public static T FromJson<T>(string json) { return default(T); }
    }

    public static class Handheld
    {
        public static void Vibrate() { }
    }

    public class AndroidJavaObject : IDisposable
    {
        public AndroidJavaObject(string className, params object[] args) { }
        public void Call(string methodName, params object[] args) { }
        public ReturnType Call<ReturnType>(string methodName, params object[] args) { return default(ReturnType); }
        public ReturnType CallStatic<ReturnType>(string methodName, params object[] args) { return default(ReturnType); }
        public FieldType GetStatic<FieldType>(string fieldName) { return default(FieldType); }
        public void Dispose() { }
    }

    public class AndroidJavaClass : AndroidJavaObject
    {
        public AndroidJavaClass(string className) : base(className) { }
    }

    public class AndroidJavaProxy
    {
        public AndroidJavaProxy(string javaInterface) { }
    }
}
"##;

const CHECK: &str = r#"<Project Sdk="Microsoft.NET.Sdk">
  <!-- GENERATED from Rust (game/ffi/src/unity.rs). Compiles every Unity script of the game
       against a copy of the Unity API it uses (UnityStubs.cs), without Unity. -->
  <PropertyGroup>
    <OutputType>Library</OutputType>
    <TargetFramework>net10.0</TargetFramework>
    <LangVersion>9.0</LangVersion>
    <Nullable>disable</Nullable>
    <EnableDefaultCompileItems>false</EnableDefaultCompileItems>
    <DefineConstants>$(DefineConstants);UNITY_ANDROID</DefineConstants>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include="UnityStubs.cs" />
    <Compile Include="../../Assets/Koru/Generated/*.cs" />
  </ItemGroup>
</Project>
"#;

/// The iOS voice for "read aloud" (KoruVoice in KoruScene.cs calls it): the text, its
/// language and pace come from the game logic.
const SPEECH_MM: &str = r##"#import <AVFoundation/AVFoundation.h>

static AVSpeechSynthesizer *koruVoice;

extern "C" void KoruSpeak(const char *text, const char *lang, float rate)
{
    if (text == NULL) return;
    if (koruVoice == nil) koruVoice = [[AVSpeechSynthesizer alloc] init];
    AVSpeechUtterance *utterance = [AVSpeechUtterance speechUtteranceWithString:[NSString stringWithUTF8String:text]];
    if (lang != NULL) utterance.voice = [AVSpeechSynthesisVoice voiceWithLanguage:[NSString stringWithUTF8String:lang]];
    utterance.rate = MIN(AVSpeechUtteranceMaximumSpeechRate, AVSpeechUtteranceDefaultSpeechRate * rate);
    [koruVoice stopSpeakingAtBoundary:AVSpeechBoundaryImmediate];
    [koruVoice speakUtterance:utterance];
}

extern "C" bool KoruSpeaking(void)
{
    return koruVoice != nil && koruVoice.speaking;
}
"##;

/// Unity's import settings of KoruSpeech.mm: built into the iOS player only.
const SPEECH_MM_META: &str = "fileFormatVersion: 2\nguid: 5b0f3c1e9a7d4e2f8c6b1a2d3e4f5a6b\nPluginImporter:\n  externalObjects: {}\n  serializedVersion: 2\n  iconMap: {}\n  executionOrder: {}\n  defineConstraints: []\n  isPreloaded: 0\n  isOverridable: 0\n  isExplicitlyReferenced: 0\n  validateReferences: 1\n  platformData:\n  - first:\n      Any: \n    second:\n      enabled: 0\n      settings: {}\n  - first:\n      iPhone: iOS\n    second:\n      enabled: 1\n      settings: {}\n  userData: \n  assetBundleName: \n  assetBundleVariant: \n";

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
            "Assets/Koru/Plugins/iOS/KoruSpeech.mm",
            format!("{HEADER}{SPEECH_MM}"),
        ),
        (
            "Assets/Koru/Plugins/iOS/KoruSpeech.mm.meta",
            SPEECH_MM_META.to_owned(),
        ),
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
            "/Library/\n/Temp/\n/Obj/\n/Logs/\n/Builds/\n/UserSettings/\n/Assets/Plugins/\n/Assets/Plugins.meta\n/Tests/Interop/bin/\n/Tests/Interop/obj/\n/Tests/UnityCheck/bin/\n/Tests/UnityCheck/obj/\n".to_owned(),
        ),
        ("Tests/Interop/Program.cs", cs(INTEROP)),
        ("Tests/Interop/Interop.csproj", CSPROJ.to_owned()),
        ("Tests/UnityCheck/UnityStubs.cs", cs(STUBS)),
        ("Tests/UnityCheck/UnityCheck.csproj", CHECK.to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bag stays open after selling: the driver knows a sale by its JSON.
    #[test]
    fn the_driver_recognises_a_sale() {
        let sell = koru_core::Command::Sell {
            id: 3,
            item: koru_core::ItemId::SweetBerry,
            all: true,
        };
        let json = serde_json::to_string(&sell).unwrap();
        assert!(json.contains(r#""type":"sell""#), "{json}");
        assert!(DRIVER.contains(r#"Contains("\"type\":\"sell\"")"#));
        let back = serde_json::to_string(&koru_core::Command::BuyBack { id: 3 }).unwrap();
        assert!(back.contains(r#""type":"buy_back""#), "{back}");
        assert!(DRIVER.contains(r#"Contains("\"type\":\"buy_back\"")"#));
        // No emoji where the font cannot draw them.
        assert!(!DRIVER.contains('🪙') && !DRIVER.contains('🏅'));
    }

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

    #[test]
    fn the_save_is_never_written_over_nor_half_written() {
        // Unity opens and writes the save through KoruSaveFile only: an unreadable save is
        // kept aside, and each one is written beside, then put in place.
        assert!(DRIVER.contains("KoruSaveFile.Open(savePath"));
        assert!(DRIVER.contains("KoruSaveFile.Write(savePath, client.Save())"));
        assert!(!DRIVER.contains("File.WriteAllText(savePath"));
        assert!(!DRIVER.contains("new KoruClient(seed, null"));
        assert!(CLIENT.contains("File.Replace(next, path, null)"));
        assert!(INTEROP.contains("the damaged save was not kept aside"));
    }

    #[test]
    fn the_back_button_closes_the_screen_on_top() {
        // Android's back button comes as Escape: it closes the team, the settings, the
        // bag, the big map or the story, the one drawn on top, and nothing else.
        let at = DRIVER
            .find("touch.keyCode == KeyCode.Escape")
            .expect("Escape handled");
        let block = &DRIVER[at..at + 600];
        let order = [
            "roster = false",
            "settingsOpen = false",
            "bagOpen = false",
            "bigMapOpen = false",
            "storyOpen = false",
        ];
        let places: Vec<usize> = order.iter().map(|o| block.find(o).expect(o)).collect();
        assert!(places.windows(2).all(|w| w[0] < w[1]), "{places:?}");
        assert!(STUBS.contains("Escape = 27"));
    }
}
