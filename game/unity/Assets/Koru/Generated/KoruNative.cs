// GENERATED from Rust (game/ffi/src/unity.rs) by `cargo run -p koru-ffi --bin koru-unity`.
// Do not edit: change the Rust generator. No rule of the game lives here.
using System;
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
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_view_environment(IntPtr model, [Out] float[] environment);
        [DllImport(Lib)] public static extern void koru_view_free(IntPtr model);
        [DllImport(Lib)] public static extern void koru_view_pose(uint anim, float phase, float amount, float time, [MarshalAs(UnmanagedType.I1)] bool calm, [Out] float[] pose);
        [DllImport(Lib)] public static extern IntPtr koru_view_image(byte[] name, uint size);
        [DllImport(Lib)] public static extern uint koru_view_image_size(IntPtr image);
        [DllImport(Lib)] [return: MarshalAs(UnmanagedType.I1)] public static extern bool koru_view_image_copy(IntPtr image, [Out] byte[] rgba);
        [DllImport(Lib)] public static extern void koru_view_image_free(IntPtr image);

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
