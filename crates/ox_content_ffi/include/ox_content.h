#ifndef OX_CONTENT_H
#define OX_CONTENT_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

enum { OX_OK = 0, OX_INVALID_INPUT = 1, OX_PARSE_ERROR = 2, OX_PANIC = 3 };
enum { OX_GFM = 1, OX_ALLOW_RAW_HTML = 2 };
typedef struct {
    const uint8_t *data;
    size_t len;
    uint32_t status;
} OxBuffer;

uint32_t ox_content_abi_version(void);
/* Input is borrowed UTF-8, at most UINT32_MAX bytes, NULL only for len=0.
 * Output is owned UTF-8 without a terminator. Check status before reading.
 * Free the unchanged buffer once, including empty results. Errors are safe to free.
 * parse returns MDAST JSON. render sanitizes HTML unless OX_ALLOW_RAW_HTML
 * is set for trusted input. OX_GFM is valid on both paths. */
OxBuffer ox_content_parse(const uint8_t *data, size_t len, uint32_t flags);
OxBuffer ox_content_render(const uint8_t *data, size_t len, uint32_t flags);
/* transform JSON: html, frontmatter, toc, errors. prepare JSON: content, frontmatter. */
OxBuffer ox_content_transform(const uint8_t *data, size_t len, uint32_t flags);
OxBuffer ox_content_prepare(const uint8_t *data, size_t len);

/* Constructors return NULL on failure. Serialize access to each handle.
 * Free each once with its matching function. Discard handles after OX_PANIC.
 * All returned buffers are independent of the handle and must be freed. */
typedef struct OxEditor OxEditor;
typedef struct OxStream OxStream;
typedef struct OxIndex OxIndex;
typedef struct { size_t start, end; OxBuffer replacement; } OxPatch;

OxEditor *ox_content_editor_new(const uint8_t *data, size_t len, uint32_t flags);
OxBuffer ox_content_editor_source(const OxEditor *editor);
OxBuffer ox_content_editor_html(const OxEditor *editor);
/* Replace [start,end) in UTF-8 source. Apply the returned [start,end) to the
 * previous UTF-8 HTML. Check replacement.status and free replacement. */
OxPatch ox_content_editor_replace(OxEditor *editor, size_t start, size_t end,
                                  const uint8_t *data, size_t len);
void ox_content_editor_free(OxEditor *editor);

OxStream *ox_content_stream_new(uint32_t flags);
/* Append complete UTF-8 chunks. JSON: deltaHtml, pendingHtml, totalBytes,
 * isFinal. final_chunk=1 commits the tail. Next append starts a new stream. */
OxBuffer ox_content_stream_append(OxStream *stream, const uint8_t *data,
                                  size_t len, uint32_t final_chunk);
uint32_t ox_content_stream_reset(OxStream *stream);
void ox_content_stream_free(OxStream *stream);

/* build takes a JSON array of {id,url,source} strings, flags 0 or OX_GFM.
 * load accepts an exported index or a generated search-index.json. */
OxIndex *ox_content_index_build(const uint8_t *data, size_t len, uint32_t flags);
OxIndex *ox_content_index_load(const uint8_t *data, size_t len);
OxBuffer ox_content_index_json(const OxIndex *index);
enum { OX_SEARCH_PREFIX = 1, OX_SEARCH_FUZZY = 2 };
OxBuffer ox_content_search(const OxIndex *index, const uint8_t *query,
                           size_t len, size_t limit, uint32_t search_flags);
void ox_content_index_free(OxIndex *index);
void ox_content_free(OxBuffer buffer);
#ifdef __cplusplus
}
#endif
#endif
