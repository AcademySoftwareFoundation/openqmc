// SPDX-License-Identifier: Apache-2.0
// Copyright Contributors to the OpenQMC Project.

/// @file
/// @details An implementation of a rank 1 lattice as described in 'Weighted
/// Compound Integration Rules with Higher Order Convergence for all N' by Fred
/// J. Hickernell, et al., made progressive with a radical inversion of the
/// sample index.

#pragma once

#include "debug.h"
#include "gpu.h"
#include "pcg.h"
#include "permute.h"

#include <stdint.h>

namespace oqmc
{

/// Rotate an integer a given distance.
///
/// Given a 32 bit unsigned integer value, offset the value a given distance,
/// and rely on integer overflow for the value to wrap around. When applied to
/// elements in a lattice, this represents a toroidal shift or rotation, upon
/// the range of representable values. When the distance is constant for all
/// elements, this can be used to efficiently randomise the values.
///
/// @param [in] value Integer value to offset.
/// @param [in] distance Distance to offset value.
/// @return Rotated integer value.
OQMC_HOST_DEVICE constexpr uint32_t rotate(uint32_t value, uint32_t distance)
{
	return value + distance;
}

/// Compute a rank 1 lattice value at an index with reversed bits.
///
/// Given a 32 bit index, where the order of bits in the index have been
/// reversed, compute a rank 1 lattice value to 32 bits of precision for a given
/// dimension. Dimensions must be within the range [0, 4).
///
/// @param [in] index Bit reversed index of element.
/// @param [in] dimension Dimension of rank 1 lattice.
/// @return Rank 1 lattice value.
OQMC_HOST_DEVICE constexpr uint32_t latticeReversedIndex(uint32_t index,
                                                         int dimension)
{
	OQMC_ASSERT(dimension >= 0);
	OQMC_ASSERT(dimension <= 3);

	// Following Rank1 lattice numbers were taken from the orignal publication
	// listed at the top of this file.

	// clang-format off
	constexpr int lattice[4] = {
		1,
		364981,
		245389,
		97823,
	};
	// clang-format on

	return lattice[dimension] * index;
}

/// Compute a randomised rank 1 lattice value.
///
/// Given an index and a patternId, compute a rank 1 lattice value. The index
/// will be shuffled in a manner that is progressive friendly. The value can be
/// multi-dimensional. For a given lattice, the patternId value must be
/// constant.
///
/// @tparam Depth Dimensional space of output, up to 4 dimensions.
/// @param [in] index Input index of lattice value.
/// @param [in] patternId Seed to randomise the lattice.
/// @param [out] sample Randomised lattice value.
template <int Depth>
OQMC_HOST_DEVICE constexpr void shuffledRotatedLattice(uint32_t index,
                                                       uint32_t patternId,
                                                       uint32_t sample[Depth])
{
	static_assert(Depth >= 1, "Pattern depth is greater or equal to one.");
	static_assert(Depth <= 4, "Pattern depth is less or equal to four.");

	index = reverseAndShuffle(index, pcg::output(patternId));

	for(int i = 0; i < Depth; ++i)
	{
		sample[i] = latticeReversedIndex(index, i);
		sample[i] = rotate(sample[i], pcg::rng(patternId));
	}
}

} // namespace oqmc
