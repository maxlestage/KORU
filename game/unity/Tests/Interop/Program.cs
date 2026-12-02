// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;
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
