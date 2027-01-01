/* Types a few words through the C interface and checks what comes of them. See the README next to this file for how to build it.
 *   type DICT_DIR USER_DIR */
#include "ayano.h"
#include <stdio.h>
#include <string.h>

static int bad;
static void expect(const char *what, const char *got, const char *want) {
    printf("%-14s %s\n", what, got ? got : "(nothing)");
    if (!got || strcmp(got, want)) { printf("  expected %s\n", want); bad = 1; }
}
static void type(ayano *a, const char *keys) { for (; *keys; keys++) ayano_key(a, (unsigned char)*keys); }
/* What the space bar does. */
static const char *space(ayano *a) { ayano_select(a, 0); return ayano_take_commit(a); }

int main(int argc, char **argv) {
    if (argc != 3 || ayano_abi() != AYANO_ABI) return 2;
    ayano *a = ayano_new(argv[2]);
    if (!a || !ayano_load_all(a, argv[1])) { puts("no dictionaries"); return 1; }

    ayano_set_lang(a, AYANO_ZH);
    type(a, "jintianwanshang");
    expect("preedit", ayano_preedit(a), "jin'tian'wan'shang");
    for (size_t i = 0; i < 5 && i < ayano_count(a); i++) printf("  %zu %s\n", i + 1, ayano_candidate(a, i));
    expect("space", space(a), "今天晚上");
    type(a, "tangjihede");
    expect("tangjihede", space(a), "ドンキ");

    ayano_config c = ayano_get_config(a);
    c.scheme = AYANO_T9;
    ayano_configure(a, &c);
    type(a, "64426");
    printf("syllables");
    for (size_t i = 0; i < ayano_syllable_count(a); i++) printf(" %s", ayano_syllable(a, i));
    puts("");
    expect("nine keys", space(a), "你好");

    ayano_set_lang(a, AYANO_JA);
    type(a, "nihongo");
    expect("preedit", ayano_preedit(a), "にほんご");
    expect("nihongo", space(a), "日本語");

    ayano_set_lang(a, AYANO_HANT);
    const uint32_t ruanti[] = {0x3116, 0x3128, 0x3122, 0x02C7, 0x310A, 0x3127, 0x02C7};
    for (size_t i = 0; i < 7; i++) ayano_key(a, ruanti[i]);
    expect("zhuyin", space(a), "軟體");

    if (!ayano_save(a)) bad = 1;
    ayano_free(a);
    return bad;
}
