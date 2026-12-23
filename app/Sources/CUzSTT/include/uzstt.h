#ifndef UZSTT_H
#define UZSTT_H
#include <stddef.h>

typedef struct uzstt_handle uzstt_handle;

/// lang: "uz","en","ru","uk" or NULL for automatic. Returns NULL on failure.
uzstt_handle *uzstt_open(const char *dir, const char *lang);
void uzstt_begin(uzstt_handle *h);
void uzstt_push(uzstt_handle *h, const float *samples, size_t n);
size_t uzstt_text(uzstt_handle *h, char *buf, size_t cap);
size_t uzstt_end(uzstt_handle *h, char *buf, size_t cap);

/// Another handle on the same models with its own language (as in uzstt_open), for a recording at the same time.
/// NULL when h was opened without the models for lang. Free with uzstt_close.
uzstt_handle *uzstt_share(const uzstt_handle *h, const char *lang);
void uzstt_close(uzstt_handle *h);
/// Final words since the last call, one "start\tend\ttext\n" line each (seconds). Repeat until it returns 0.
size_t uzstt_words(uzstt_handle *h, char *buf, size_t cap);
/// Only the part of the text that may still change.
size_t uzstt_partial(uzstt_handle *h, char *buf, size_t cap);
#endif
