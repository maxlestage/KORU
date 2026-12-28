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

/* A place ("Meadow"…), a creature ("koruval"…, stage 0 to 2) or a particle ("heart",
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

/* The texture of a part (its number, see koru_view_texture_copy), or -1. */
int32_t koru_view_part_texture(const KoruModel *model, uint32_t part);

/* A textured part's texture coordinates: 2 floats per vertex, from the top left. */
bool koru_view_part_uvs(const KoruModel *model, uint32_t part, float *out);

/* The size in bytes of a texture (a JPEG picture), 0 if there is none. */
uint32_t koru_view_texture_size(uint32_t index);

/* Copies a texture's JPEG bytes. */
bool koru_view_texture_copy(uint32_t index, uint8_t *out);
/* 27 floats: sky top, sky horizon, fog (rgb), fog start, fog end, sun direction (xyz),
   sun, ambient (rgb), camera, target (xyz), vertical field of view. */
bool koru_view_environment(const KoruModel *model, float *out);
void koru_view_free(KoruModel *model);
/* 9 floats: offset xyz, rotation xyz (degrees), scale xyz. */
void koru_view_pose(uint32_t anim, float phase, float amount, float time, bool calm, float *out);

/* Interface images: "panel", "button", "button_main", "button_pressed", "bar_track",
   "bar_energy", "bar_trust", "bar_bond", "bar_xp", "logo", "portrait:<species>:<stage>".
   RGBA, rows from the bottom. */
KoruImage *koru_view_image(const char *name, uint32_t size);
/* The map of `radius` metres around the player (60 little, 160 big), turned by `turn`
   degrees (the way the camera looks is up). Free it with koru_view_image_free. */
KoruImage *koru_game_map_image(const KoruGame *game, uint32_t size, float turn, float radius);
/* On which side of the screen something `east` and `north` metres from the player is,
   the camera turned by `turn` degrees: 0 ahead, then clockwise to 7 (ahead on the left),
   the words in the state's "bearings"; -1 right by the player. */
int32_t koru_view_bearing(float east, float north, float turn);
/* The nearest place of each kind on the map of `radius` metres, to go there with one
   press: JSON [{"label", "east", "north"}], the label in the game's language. Free with
   koru_string_free. */
char *koru_game_map_places(const KoruGame *game, float radius);
uint32_t koru_view_image_size(const KoruImage *image);
bool koru_view_image_copy(const KoruImage *image, uint8_t *out);
void koru_view_image_free(KoruImage *image);

/* ---- The open world (koru-view director): the same on phones and in the browser ---- */

typedef struct KoruDirector KoruDirector;

KoruDirector *koru_director_new(void);
void koru_director_free(KoruDirector *director);
/* Shows the game now, with the effects of its last command, at `now` seconds. */
void koru_director_show(KoruDirector *director, KoruGame *game, double now);
/* Moves everything on, for a screen of this width / height, and lists what to draw. */
void koru_director_step(KoruDirector *director, double now, float dt, float aspect);
/* 8 floats: eye (xyz), target (xyz), vertical field of view, far clipping distance. */
void koru_director_camera(const KoruDirector *director, float *out);
/* Writes 3 floats: the character the camera follows (its chest); false in battles. */
bool koru_director_focus(const KoruDirector *director, float *out);
/* 27 floats, as koru_view_environment: the light now. */
void koru_director_environment(const KoruDirector *director, float *out);
bool koru_director_calm(const KoruDirector *director);
/* Whether something moves (the character, an effect, the camera): draw 30 pictures a
   second then, 15 otherwise, to save the battery. */
bool koru_director_busy(const KoruDirector *director);
uint32_t koru_director_draw_count(const KoruDirector *director);
/* 13 floats: position, rotation (degrees), scale, parts' time, burst phase or -1,
   effect animation or 0, time since the effect, creature (1/0), sky (1/0). Returns the
   key of the model (for koru_view_model), owned by the director until its next step. */
const char *koru_director_draw(const KoruDirector *director, uint32_t index, float *out);
/* Thick grass near the player when it must be rebuilt, else NULL. Free with koru_view_free. */
KoruModel *koru_director_grass(KoruDirector *director);
/* A tap (pixels from the top left): a JSON array of command strings to try in order, or
   NULL. Free with koru_string_free. */
char *koru_director_tap(const KoruDirector *director, float x, float y, float width, float height);
/* A joystick step (x, y from -1 to 1, right and up): a command (JSON) or NULL.
   Free with koru_string_free. */

/* Turns the camera around the character by `degrees` (a drag across the world). */
void koru_director_orbit(KoruDirector *director, float degrees);
/* Tilts the camera by `degrees` (a drag up or down): more looks down from higher. */
void koru_director_tilt(KoruDirector *director, float degrees);
/* Brings the camera closer (`factor` below 1) or further (above 1). */
void koru_director_zoom(KoruDirector *director, float factor);
char *koru_director_steer(const KoruDirector *director, float x, float y);
/* The joystick as it is held now (x, y from -1 to 1; 0, 0 when let go): the character
   walks every frame. */
void koru_director_drive(KoruDirector *director, float x, float y);
/* When the joystick is let go: the command (JSON) telling the game where the character
   stops, or NULL. Free with koru_string_free. */
char *koru_director_settle(const KoruDirector *director);
/* A touch on the map (u, v from -1 to 1, right and down; the map of `radius` metres,
   60 little or 160 big, turned by `turn` degrees): the character walks there on its
   own. False off the round map. */
bool koru_director_head_for_map(KoruDirector *director, float u, float v, float turn, float radius);
/* Walks on its own to the place `east`, `north` metres from the character (a place of
   koru_game_map_places). */
void koru_director_head_for(KoruDirector *director, float east, float north);
/* Forgets the place of the little map (the joystick takes over). */
void koru_director_stop_heading(KoruDirector *director);
/* The joystick to the place of the little map in out[2] (0, 0 once there: settle).
   False when it goes nowhere. */
bool koru_director_guide(KoruDirector *director, float *out);
/* A model by its key ("creature:koruval:1", "life:rabbit", "sky:Meadow:dome"…). */
KoruModel *koru_view_model(const char *key);
/* The whole valley with its land, in one model (for pictures; engines stream chunks). */
KoruModel *koru_view_open_world(void);
/* The valley's landmarks (props of the places, stream, signposts), always there. */
KoruModel *koru_view_valley(void);
/* A chunk of land (32 m) of the endless world, the same every time. */
KoruModel *koru_view_chunk(int32_t x, int32_t z);
/* After a step: the next chunk to load / to drop (2 integers), false when none. */
bool koru_director_chunk_load(KoruDirector *director, int32_t *out);
bool koru_director_chunk_drop(KoruDirector *director, int32_t *out);
/* 5 floats: gloss, fog, outline (m), near fade (m), pattern (1 land, 2 water). */
bool koru_view_part_style(const KoruModel *model, uint32_t part, bool creature, float *out);
/* When a part is drawn: 0 always, 1 only up close, 2 only far away (a lighter copy). */
uint8_t koru_view_part_lod(const KoruModel *model, uint32_t part);

#ifdef __cplusplus
}
#endif

#endif /* KORU_H */
