#ifndef CIVKIT_H
#define CIVKIT_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Inputs are borrowed UTF-8 strings terminated by NUL. JSON responses are
   UTF-8 and NUL-terminated. Release each response once using civkit_free. */
char *civkit_call(const char *request_json);
char *civkit_list(void);
char *civkit_describe(const char *id);

/* Pass the raw ASCII DXF bytes, with no terminator. Formats are 0 (JSON report)
   and 1 (CSV schedule). Errors in either format are returned as a JSON envelope.
   Release the response with civkit_free. */
#define CIVKIT_DRAWING_JSON 0u
#define CIVKIT_DRAWING_CSV 1u
size_t civkit_dxf_max_input_bytes(void);
char *civkit_analyze_dxf(const uint8_t *input, size_t length, uint32_t format);

/* Pass the original unmodified response pointer, or NULL. */
void civkit_free(char *response);

/* Borrowed strings valid until the library is unloaded. */
const char *civkit_version(void);
const char *civkit_disclaimer(void);
uint32_t civkit_abi_version(void);

#ifdef __cplusplus
}
#endif

#endif
