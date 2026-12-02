/*
 * KORU — the native interface of the game logic (written in Rust, koru-ffi).
 * Everything crosses as UTF-8 JSON. Strings returned by the library are freed with
 * koru_string_free, games with koru_game_free.
 */
#ifndef KORU_H
#define KORU_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct KoruGame KoruGame;

/* A new game (save NULL or empty) or a saved one; lang is "fr", "en" or "es".
   NULL when the save cannot be read. */
KoruGame *koru_game_new(uint64_t seed, const char *save, const char *lang);

/* Plays one command (JSON). Returns {"ok":true,"events":[…],"state":{…}} or
   {"ok":false,"error":"…"}. */
char *koru_game_apply(KoruGame *game, const char *command);

/* The current state with the localized buttons (JSON). */
char *koru_game_state(const KoruGame *game);

/* The save (JSON), to keep on the device. */
char *koru_game_save(const KoruGame *game);

/* Changes the language of texts. False for an unknown code. */
bool koru_game_set_lang(KoruGame *game, const char *lang);

void koru_game_free(KoruGame *game);
void koru_string_free(char *s);

/* ---- Presentation (koru-view): what the engine draws ---- */

typedef struct KoruModel KoruModel;
typedef struct KoruImage KoruImage;

/* The staging of the game now (JSON): place, actors, camera. */
char *koru_game_stage(const KoruGame *game);

/* A place ("Meadow"…), a creature ("fernu"…, stage 0 to 2) or a particle ("heart",
   "sparkle"). NULL when unknown. Free with koru_view_free. */
KoruModel *koru_view_place(const char *place);
KoruModel *koru_view_creature(const char *species, uint8_t stage);
KoruModel *koru_view_particle(const char *name);
uint32_t koru_view_part_count(const KoruModel *model);
uint32_t koru_view_part_vertex_count(const KoruModel *model, uint32_t part);
uint32_t koru_view_part_index_count(const KoruModel *model, uint32_t part);
/* 6 floats: pivot xyz, animation, phase, amount. */
bool koru_view_part_info(const KoruModel *model, uint32_t part, float *out);
/* positions and normals: 3 floats per vertex; colors: 4 (sRGB, alpha 1 lit, 0 glowing). */
bool koru_view_part_copy(const KoruModel *model, uint32_t part, float *positions, float *normals, float *colors, uint32_t *indices);
/* 27 floats: sky top, sky horizon, fog (rgb), fog start, fog end, sun direction (xyz),
   sun, ambient (rgb), camera, target (xyz), vertical field of view. */
bool koru_view_environment(const KoruModel *model, float *out);
void koru_view_free(KoruModel *model);
/* 9 floats: offset xyz, rotation xyz (degrees), scale xyz. */
void koru_view_pose(uint32_t anim, float phase, float amount, float time, bool calm, float *out);

/* Interface images: "panel", "button", "button_main", "button_pressed", "bar_track",
   "bar_energy", "bar_trust", "bar_bond", "logo", "portrait:<species>:<stage>".
   RGBA, rows from the bottom. */
KoruImage *koru_view_image(const char *name, uint32_t size);
uint32_t koru_view_image_size(const KoruImage *image);
bool koru_view_image_copy(const KoruImage *image, uint8_t *out);
void koru_view_image_free(KoruImage *image);

#ifdef __cplusplus
}
#endif

#endif /* KORU_H */
