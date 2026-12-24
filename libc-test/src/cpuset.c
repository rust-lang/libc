#define _GNU_SOURCE
#include <sched.h>
#include <stddef.h>

size_t cpu_alloc_size_ffi(int count) {
	return CPU_ALLOC_SIZE(count);
}
