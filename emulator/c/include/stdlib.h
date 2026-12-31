#pragma once

#include <stddef.h>

#define abs(x) __builtin_abs(x)

void qsort(void *base, size_t count, size_t size, int (*compare)(const void *, const void *));
