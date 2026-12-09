// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;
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
