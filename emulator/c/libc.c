// Functions that are not provided by the Rust compiler builtins

#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

char *strcpy(char *dst, const char *src) {
	stpcpy(dst, src);
	return dst;
}

char *stpcpy(char *dst, const char *src) {
	while((*dst = *src) != '\0') {
		dst++;
		src++;
	}

	return dst;
}

char *strncpy(char *dst, const char *src, size_t n) {
	const size_t length = strnlen(src, n);
	memcpy(dst, src, length);
	memset(dst + length, 0, n - length);
	return dst;
}

char *strcat(char *dst, const char *src) {
	strcpy(dst + strlen(dst), src);
	return dst;
}

char *strncat(char *dst, const char *src, size_t n) {
	const size_t length = strnlen(src, n);
	char *end = dst + strlen(dst);
	memcpy(end, src, length);
	end[length] = '\0';
	return dst;
}

int strncmp(const char *a, const char *b, size_t n) {
	for(size_t i = 0; i < n; i++) {
		if((a[i] != b[i]) || (a[i] == '\0')) {
			return (uint8_t)a[i] - (uint8_t)b[i];
		}
	}

	return 0;
}

size_t strnlen(const char *s, size_t n) {
	size_t length = 0;
	while((length < n) && (s[length] != '\0')) {
		length++;
	}

	return length;
}

char *strchr(const char *s, int c) {
	while(*s != (char)c) {
		if(*s == '\0') {
			return NULL;
		}
		s++;
	}

	return (char *)s;
}

char *strrchr(const char *s, int c) {
	const char *last = NULL;
	do {
		if(*s == (char)c) {
			last = s;
		}
	} while(*s++ != '\0');

	return (char *)last;
}

static size_t span(const char *s, const char *chars, bool contained) {
	size_t length = 0;
	while((s[length] != '\0') && ((strchr(chars, s[length]) != NULL) == contained)) {
		length++;
	}

	return length;
}

size_t strspn(const char *s, const char *accept) {
	return span(s, accept, true);
}

size_t strcspn(const char *s, const char *reject) {
	return span(s, reject, false);
}

void qsort(void *base, size_t count, size_t size, int (*compare)(const void *, const void *)) {
	uint8_t *data = base;

	for(size_t i = 1; i < count; i++) {
		for(size_t j = i; (j > 0) && (compare(&data[(j - 1) * size], &data[j * size]) > 0); j--) {
			for(size_t k = 0; k < size; k++) {
				const uint8_t tmp = data[(j - 1) * size + k];
				data[(j - 1) * size + k] = data[j * size + k];
				data[j * size + k] = tmp;
			}
		}
	}
}
