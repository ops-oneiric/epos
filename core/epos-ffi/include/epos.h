/* Epos engine C interface. See core/epos-ffi/src/lib.rs for the request
 * and reply formats (JSON). */
#ifndef EPOS_H
#define EPOS_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Point the engine at its grammar directory. 0 = ok, 1 = already set,
 * 2 = bad argument. Call once, before epos_call. */
int32_t epos_init(const char *root);

/* Run one JSON request; the reply is a JSON string to free with epos_free. */
char *epos_call(const char *request);

/* Release a reply from epos_call. */
void epos_free(char *reply);

#ifdef __cplusplus
}
#endif

#endif
