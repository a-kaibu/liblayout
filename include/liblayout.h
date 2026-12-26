#ifndef LIBLAYOUT_H
#define LIBLAYOUT_H
#include <stdint.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Source of truth for Rust and C. Use decimal literals here (see build.rs). */
#define LL_ABI 1
#define LL_MAX_LAYERS 64
#define LL_MAX_SIDE 16384
#define LL_MAX_DOC 1048576u
typedef struct LLDocument LLDocument;
typedef struct LLSource {
    uint32_t width, height, sar_num, sar_den;
} LLSource;

/* Pass valid, aligned, non-overlapping buffers for the declared lengths.
 * Supply exactly ll_video_count() entries to ll_compile. Use an independent
 * handle for each filter. Destroy each successful parse exactly once.
 * NULL is accepted for error, and ll_destroy(NULL) is a no-op.
 * No concurrent access to a document. All strings are UTF-8.
 * On failure return NULL/-1 and populate error (capacity includes NUL).
 * All returned views belong to the document until next compile or destroy. */
LLDocument *ll_parse(uint32_t abi, const char *doc, size_t len,
                     uint32_t width, uint32_t height, uint32_t fps_num, uint32_t fps_den,
                     char *error, size_t capacity);
uint32_t ll_video_count(const LLDocument *doc);
int32_t ll_compile(LLDocument *doc, const LLSource *sources, uint32_t count,
                   char *error, size_t capacity);
const char *ll_scene(const LLDocument *doc);
uint32_t ll_text_count(const LLDocument *doc);
/* Unpremultiplied RGBA8, stride = width * 4. */
const uint8_t *ll_text(const LLDocument *doc, uint32_t index, uint32_t *width, uint32_t *height);
void ll_destroy(LLDocument *doc);

/* Parse a full permutation of count video slots. Write exactly count bytes
 * on success (0), leaving out untouched on failure (-1). */
int32_t ll_parse_order(const char *arg, size_t len, uint32_t count, uint8_t *out);

#ifdef __cplusplus
}
#endif
#endif
