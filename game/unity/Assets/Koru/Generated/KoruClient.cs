// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;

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

        /// The nearest place of each kind on the map, to go there with one press.
        public KoruPlaceDto[] MapPlaces(float radius)
        {
            string json = KoruNative.Take(KoruNative.koru_game_map_places(game, radius));
            if (string.IsNullOrEmpty(json)) return new KoruPlaceDto[0];
            var places = JsonUtility.FromJson<KoruPlacesDto>("{\"list\":" + json + "}");
            return places != null && places.list != null ? places.list : new KoruPlaceDto[0];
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
}
