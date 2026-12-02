// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;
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
