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
            File.WriteAllText(savePath, client.Save());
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
