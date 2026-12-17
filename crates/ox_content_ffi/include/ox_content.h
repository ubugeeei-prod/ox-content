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
void ox_content_free(OxBuffer buffer);
#ifdef __cplusplus
}
#endif
#endif
