// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;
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
