/* Ayano, an input method engine for Chinese, Japanese and English. Link with ayano_c.
 *
 * An engine belongs to one thread at a time. Text is UTF-8. A string that is returned belongs to the engine and lasts until
 * the next call with the same engine. If something breaks inside the engine, the call answers false or nothing, what was
 * typed waits in ayano_take_commit, and the engine goes on from what it last saved.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later */
#ifndef AYANO_H
#define AYANO_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

/* Goes up when something here changes in a way that programs have to follow. Compare it with ayano_abi(). */
#define AYANO_ABI 1

typedef struct ayano ayano;

enum { AYANO_ZH = 0, AYANO_EN = 1, AYANO_JA = 2, AYANO_HANT = 3 };
/* More dictionaries: anime and games, for simplified Chinese; Japanese names offered while typing Chinese. Load them before the Chinese ones. */
enum { AYANO_MOE = 16, AYANO_JP = 17 };
/* AYANO_T9 takes the digits 2 to 9, AYANO_ZHUYIN the symbols themselves (U+3105...) and the tone marks. The four after AYANO_FULL are shuangpin. */
enum { AYANO_FULL = 0, AYANO_FLYPY = 1, AYANO_ZRM = 2, AYANO_MSPY = 3, AYANO_SOGOU = 4, AYANO_T9 = 5, AYANO_ZHUYIN = 6 };
/* Sounds that are not told apart: z/zh, c/ch, s/sh, n/l, f/h, r/l, an/ang, en/eng, in/ing. */
enum { AYANO_FUZZY_ZH = 1, AYANO_FUZZY_CH = 2, AYANO_FUZZY_SH = 4, AYANO_FUZZY_NL = 8, AYANO_FUZZY_FH = 16, AYANO_FUZZY_RL = 32, AYANO_FUZZY_ANG = 64, AYANO_FUZZY_ENG = 128, AYANO_FUZZY_ING = 256 };

typedef struct ayano_config {
    int32_t scheme;      /* how simplified Chinese is typed */
    int32_t hant;        /* how traditional Chinese is typed */
    uint32_t fuzzy;      /* AYANO_FUZZY_... */
    int32_t japanese;    /* Japanese while typing Chinese: 0 none, 1 first when typed alone, 2 preferred in sentences too */
    int32_t tz_minutes;  /* local time minus UTC, for words such as jintian, which offer the date */
    bool typos;          /* take slips of the finger into account */
    bool emoji;
    bool mix_english;    /* English words while typing Chinese */
    bool learn;          /* turn it off where nothing may be remembered */
    bool predict;        /* candidates to go on with after a word */
    bool autocorrect;    /* in English */
} ayano_config;

int32_t ayano_abi(void);

/* ---- Setting up ---- */

/* user_dir: an existing directory where learned words are kept. One engine at a time may use it. NULL if it is not valid UTF-8. */
ayano *ayano_new(const char *user_dir);
/* Saves, then frees. */
void ayano_free(ayano *a);
/* dict: a language or one of the two above. */
bool ayano_load(ayano *a, int32_t dict, const char *path);
/* Loads zh.bin, en.bin, ja.bin, hant.bin, moe.bin and jp.bin, as far as they are in the directory. Returns how many were loaded. */
int32_t ayano_load_all(ayano *a, const char *dict_dir);
/* The settings in force; at first the usual ones. */
ayano_config ayano_get_config(ayano *a);
/* False, and nothing changes, if there is no such scheme. What was being typed in Chinese is dropped. */
bool ayano_configure(ayano *a, const ayano_config *c);
/* Drops what was being typed. */
bool ayano_set_lang(ayano *a, int32_t lang);

/* ---- Keys ---- */

/* False if the key is none that the engine composes with: then commit the first candidate, if it is composing, and let the key through. */
bool ayano_key(ayano *a, uint32_t c);
/* The same for a touch: n other keys it may have been meant for (at most 4), a to z, and how unlikely each is next to c, as -ln(p / p of c). */
bool ayano_key_near(ayano *a, uint32_t c, const uint8_t *keys, const float *costs, size_t n);
/* False if nothing is being typed: then delete in the text, and say so with ayano_erased. */
bool ayano_backspace(ayano *a);
bool ayano_is_composing(ayano *a);
/* What is being typed, for display. */
const char *ayano_preedit(ayano *a);

/* ---- Candidates ---- */

size_t ayano_count(ayano *a);
/* NULL behind the last one. */
const char *ayano_candidate(ayano *a, size_t i);
/* True if this finished something that now waits in ayano_take_commit; false if the rest of what was typed still needs choosing. */
bool ayano_select(ayano *a, size_t i);
/* Commits the letters as they were typed, as Enter does. */
bool ayano_commit_raw(ayano *a);
/* What goes into the text now, perhaps nothing. Ask after every call that may commit. */
const char *ayano_take_commit(ayano *a);
/* Never offer this candidate again. */
bool ayano_forget(ayano *a, size_t i);

/* On nine keys: what the first digits may be read as, and the user's choice among them. */
size_t ayano_syllable_count(ayano *a);
const char *ayano_syllable(ayano *a, size_t i);
bool ayano_pick_syllable(ayano *a, size_t i);

/* ---- What happens in the text ---- */

/* Drops what is being typed, and what came before no longer counts. For a new text field, or when the cursor was moved. */
void ayano_reset(ayano *a);
/* Punctuation, or anything else that did not come from the engine, went into the text. */
void ayano_committed_other(ayano *a);
/* The text before the cursor, if the engine did not just write it: in English the word before, in Chinese any. May be NULL. */
void ayano_set_context(ayano *a, const char *before);
/* So many characters before the cursor were deleted by hand. What was learned from them is taken back. */
void ayano_erased(ayano *a, size_t characters);

/* ---- Glide typing, Chinese and English ---- */

/* Where a to z lie: x and y of the middle of each, 52 numbers, in units of one key width and one row height; high: row height / key width. */
void ayano_keys(ayano *a, const float *xy, float high);
/* A stroke: n points in the same units, and when each was reached in ms, or NULL. caps: the word begins with a capital. */
bool ayano_glide(ayano *a, const float *xy, const float *ms, size_t n, bool caps);
/* The finger was lifted. */
void ayano_end_glide(ayano *a);

/* ---- Learned words ---- */

/* On disk once it returns. */
bool ayano_save(ayano *a);
/* In the background. Call it now and then, for instance when the keyboard is hidden. */
void ayano_save_soon(ayano *a);
/* Uses less memory until the next key. */
void ayano_rest(ayano *a);
bool ayano_clear_learned(ayano *a);

#ifdef __cplusplus
}
#endif
#endif
