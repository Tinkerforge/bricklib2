#pragma once

#define NAN      __builtin_nanf("")
#define isnan(x) __builtin_isnan(x)
#define fabsf(x) __builtin_fabsf(x)
#define fabs(x)  __builtin_fabs(x)
#define sqrtf(x) __builtin_sqrtf(x)

float acosf(float x);
