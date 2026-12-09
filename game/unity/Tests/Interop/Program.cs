// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;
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
