// SPDX-License-Identifier: Apache-2.0
// Copyright Contributors to the OpenQMC Project.

/// @file
/// @details Defines an assertion macro for checking preconditions in debug
/// builds. It uses assert from the C library where one is available, and
/// otherwise, such as on freestanding targets, checks nothing.

#pragma once

#if __has_include(<assert.h>)
#include <assert.h>
/// Check that an expression holds, unless NDEBUG is defined.
#define OQMC_ASSERT(expression) assert(expression)
#else
/// Check nothing, as no C library assert is available.
#define OQMC_ASSERT(expression) ((void)0)
#endif
