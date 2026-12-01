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

#ifdef __cplusplus
}
#endif

#endif /* KORU_H */
