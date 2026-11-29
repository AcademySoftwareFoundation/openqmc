// SPDX-License-Identifier: Apache-2.0
// Copyright Contributors to the OpenQMC Project.

// Calls every function in the C ABI from freestanding WebAssembly, which has no
// C library and no way to print. The host calls the exported check function,
// which traps if any check fails. Mirrors the Zig example in examples/zig.

const std = @import("std");
const oqmc = @import("oqmc");

fn require(condition: bool) void {
    if (!condition) @trap();
}

fn checkDraws(sampler: *const oqmc.oqmc_sampler) void {
    var integers: [4]u32 = undefined;
    var floats: [4]f32 = undefined;

    oqmc.oqmc_sampler_draw_sample_u(sampler, integers.len, &integers);
    oqmc.oqmc_sampler_draw_sample_f(sampler, floats.len, &floats);

    for (floats) |value| {
        require(value >= 0 and value < 1);
    }

    oqmc.oqmc_sampler_draw_rnd_u(sampler, integers.len, &integers);
    oqmc.oqmc_sampler_draw_rnd_f(sampler, floats.len, &floats);

    for (floats) |value| {
        require(value >= 0 and value < 1);
    }
}

export fn check() void {
    require(oqmc.oqmc_sampler_name() != null);

    // The cache holds tables of 32 bit integers. The allocator grows the
    // module's linear memory, so needs no C library.
    const allocator = std.heap.wasm_allocator;
    const cache = allocator.alignedAlloc(u8, .of(u32), oqmc.oqmc_sampler_cache_size()) catch @trap();
    defer allocator.free(cache);

    oqmc.oqmc_sampler_initialise_cache(cache.ptr);

    var sampler = oqmc.oqmc_sampler_create(2, 3, 0, 0, cache.ptr);
    checkDraws(&sampler);

    sampler = oqmc.oqmc_sampler_new_domain(&sampler, 1);
    checkDraws(&sampler);

    const split = oqmc.oqmc_sampler_new_domain_split(&sampler, 2, 4, 3);
    checkDraws(&split);

    const distrib = oqmc.oqmc_sampler_new_domain_distrib(&sampler, 3, 1);
    checkDraws(&distrib);

    const chain = oqmc.oqmc_sampler_new_domain_chain(&sampler, 4, 1);
    checkDraws(&chain);
}
