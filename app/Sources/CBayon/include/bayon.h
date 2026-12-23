#ifndef BAYON_H
#define BAYON_H
#include <stddef.h>

typedef struct bayon_handle bayon_handle;

/// lang: "uz","en","ru","uk" or NULL for automatic. Returns NULL on failure.
bayon_handle *bayon_open(const char *dir, const char *lang);
void bayon_begin(bayon_handle *h);
void bayon_push(bayon_handle *h, const float *samples, size_t n);
size_t bayon_text(bayon_handle *h, char *buf, size_t cap);
size_t bayon_end(bayon_handle *h, char *buf, size_t cap);

/// Another handle on the same models with its own language (as in bayon_open), for a recording at the same time.
/// NULL when h was opened without the models for lang. Free with bayon_close.
bayon_handle *bayon_share(const bayon_handle *h, const char *lang);
void bayon_close(bayon_handle *h);
/// Final words since the last call, one "start\tend\ttext\n" line each (seconds). Repeat until it returns 0.
size_t bayon_words(bayon_handle *h, char *buf, size_t cap);
/// Only the part of the text that may still change.
size_t bayon_partial(bayon_handle *h, char *buf, size_t cap);
/// The user's names and terms, one a line, for recordings begun after this; NULL or "" for none.
void bayon_set_words(bayon_handle *h, const char *lines);
/// The alphabet of Uzbek text from now on: "eski" (sh ch), "yangi" (ş ç, the default), "kirill".
void bayon_set_alphabet(bayon_handle *h, const char *name);
/// Text of a whole recording at once, many times faster than feeding it with bayon_push.
size_t bayon_transcribe(bayon_handle *h, const float *samples, size_t n, char *buf, size_t cap);
/// The language of the last recording ("uz", ...), "" when there were several or none.
size_t bayon_spoken(bayon_handle *h, char *buf, size_t cap);
/// Text of another recognizer in lang, in everyday spelling: with the user's names and in the chosen alphabet.
size_t bayon_write(bayon_handle *h, const char *text, const char *lang, char *buf, size_t cap);
#endif
