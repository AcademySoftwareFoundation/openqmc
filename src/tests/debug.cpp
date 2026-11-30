// SPDX-License-Identifier: Apache-2.0
// Copyright Contributors to the OpenQMC Project.

#include <oqmc/debug.h>

#include <gtest/gtest.h>

namespace
{

TEST(DebugTest, AssertTrue)
{
	OQMC_ASSERT(true);
}

TEST(DebugTest, AssertFalse)
{
	// Aborts in debug builds, and checks nothing when NDEBUG is defined.
	EXPECT_DEBUG_DEATH(OQMC_ASSERT(false), "");
}

} // namespace
