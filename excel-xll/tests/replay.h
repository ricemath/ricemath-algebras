/* Public harness checks, implemented in a separate translation unit. */
#ifndef RICEMATH_XLL_REPLAY_H
#define RICEMATH_XLL_REPLAY_H
#include <minwindef.h>
int xll_samples(HMODULE dll);
int xll_replay(HMODULE dll, const char *path);
int xll_exact(HMODULE dll);
#endif
