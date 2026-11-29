// SPDX-License-Identifier: Apache-2.0
// Copyright Contributors to the OpenQMC Project.

/// @file
/// @details An efficient implementation of progressive multi-jittered (0,2)
/// sequences. This can be used to construct higher level sampler types. The
/// method is based on 'Stochastic Generation of (t, s) Sample Sequences' by
/// Andrew Helmer, et al. As progressive multi-jittered (0,2) XOR tables only
/// produce the first pair of the four dimensions, the second pair is a
/// randomisation of the first.

#pragma once

#include "debug.h"
#include "lookup.h"
#include "pcg.h"

#include <stdint.h>

namespace oqmc
{

/// Initialise a table with a progressive mult-jittered (0,2) sequence.
///
/// Given a data array and size, compute the corresponding progressive
/// multi-jittered (0,2) sequence value for each element of the array. Each
/// element in the array is a 4 dimensional sample. Number of samples must be
/// larger than zero and no more than 2^16. The caller provides scratch memory
/// so that the function needs no allocation.
///
/// @param [in] nsamples Size of the table and scratch arrays.
/// @param [out] table Output array of 4 dimensional samples.
/// @param [out] scratch Working array of 2 dimensional samples. Contents on
/// return are unspecified.
inline void stochasticPmjInit(int nsamples, uint32_t table[][4],
                              uint32_t scratch[][2])
{
	[[maybe_unused]] constexpr auto maxIndexSize =
	    0x10000; // 2^16 index upper limit.

	OQMC_ASSERT(nsamples >= 1);
	OQMC_ASSERT(nsamples <= maxIndexSize);

	// clang-format off
	constexpr uint16_t pmjXors[2][16] = {
		{
		0b0000000000000000,
		0b0000000000000000,
		0b0000000000000010,
		0b0000000000000110,
		0b0000000000000110,
		0b0000000000001110,
		0b0000000000110110,
		0b0000000001001110,
		0b0000000000010110,
		0b0000000000101110,
		0b0000001001110110,
		0b0000011011001110,
		0b0000011100010110,
		0b0000110000101110,
		0b0011000001110110,
		0b0100000011001110,
		},

		{
		0b0000000000000000,
		0b0000000000000001,
		0b0000000000000011,
		0b0000000000000011,
		0b0000000000000111,
		0b0000000000011011,
		0b0000000000100111,
		0b0000000000001011,
		0b0000000000010111,
		0b0000000100111011,
		0b0000001101100111,
		0b0000001110001011,
		0b0000011000010111,
		0b0001100000111011,
		0b0010000001100111,
		0b0000000010001011,
		},
	};
	// clang-format on

	OQMC_ASSERT(scratch);

	auto state = pcg::init();

	for(int k = 0; k < 2; ++k)
	{
		scratch[0][k] = pcg::rng(state);
	}

	for(int prevLen = 1, logN = 0; prevLen < nsamples; prevLen *= 2, ++logN)
	{
		for(int i1 = 0, i2 = prevLen; i1 < prevLen && i2 < nsamples; ++i1, ++i2)
		{
			for(int k = 0; k < 2; ++k)
			{
				const auto swapBit = 0x80000000u >> logN;
				const auto bitMask = swapBit - 1;

				const auto j = i1 ^ pmjXors[k][logN];

				const auto prevStratum = scratch[j][k] & ~bitMask;
				const auto nextStratum = prevStratum ^ swapBit;

				scratch[i2][k] = nextStratum | (pcg::rng(state) & bitMask);
			}
		}
	}

	for(int i = 0; i < nsamples; ++i)
	{
		shuffledScrambledLookup<2, 2>(i, pcg::hash(0), scratch, &table[i][0]);
		shuffledScrambledLookup<2, 2>(i, pcg::hash(1), scratch, &table[i][2]);
	}
}

} // namespace oqmc
