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
