#define _GNU_SOURCE
#include <stddef.h>
#include <string.h>
#include <sys/un.h>

size_t sun_len_ffi(const struct sockaddr_un *s) {
	return SUN_LEN(s);
}
