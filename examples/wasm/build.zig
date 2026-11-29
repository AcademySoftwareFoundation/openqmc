// SPDX-License-Identifier: Apache-2.0
// Copyright Contributors to the OpenQMC Project.

const std = @import("std");
const Sampler = @import("openqmc").Sampler;

pub fn build(b: *std.Build) void {
    // Build for freestanding WebAssembly, which has no C library, to check
    // that the library and its module need none.
    const target = b.resolveTargetQuery(.{
        .cpu_arch = .wasm32,
        .os_tag = .freestanding,
    });
    const optimize = b.standardOptimizeOption(.{});

    const sampler = b.option(Sampler, "sampler", "Sampler wrapped by OpenQMC");

    const openqmc = b.dependency("openqmc", .{
        .target = target,
        .optimize = optimize,
        .sampler = sampler,
    });

    // A module with no entry point, which exports its functions to the host.
    const exe = b.addExecutable(.{
        .name = "example-wasm",
        .root_module = b.createModule(.{
            .root_source_file = b.path("src/main.zig"),
            .target = target,
            .optimize = optimize,
            .imports = &.{
                .{ .name = "oqmc", .module = openqmc.module("oqmc") },
            },
        }),
    });
    exe.entry = .disabled;
    exe.rdynamic = true;
    b.installArtifact(exe);

    // Call the exported check function with Wasmtime, which fails on a trap.
    const run = b.addSystemCommand(&.{ "wasmtime", "run", "--invoke", "check" });
    run.addArtifactArg(exe);
    b.step("run", "Run the example").dependOn(&run.step);
}
