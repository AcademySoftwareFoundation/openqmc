// SPDX-License-Identifier: Apache-2.0
// Copyright Contributors to the OpenQMC Project.

use std::env;

const SAMPLERS: [&str; 6] = ["pmj", "pmjbn", "sobol", "sobolbn", "lattice", "latticebn"];

fn main() {
    // The C ABI library wraps a single sampler. The default is applied here,
    // rather than as a default feature, so that a crate depending on this one
    // without choosing a sampler doesn't block another crate from choosing.
    let enabled: Vec<&str> = SAMPLERS
        .into_iter()
        .filter(|name| env::var_os(format!("CARGO_FEATURE_{}", name.to_uppercase())).is_some())
        .collect();
    let sampler = match enabled.as_slice() {
        [] => "pmjbn",
        [sampler] => *sampler,
        _ => panic!(
            "enable at most one sampler feature, found {enabled:?}. Run \
             `cargo tree -e features -i openqmc` to see which crates enable \
             them. Libraries should leave the sampler to the final binary."
        ),
    };
    let sampler_macro = format!("OQMC_CABI_SAMPLER_{}", sampler.to_uppercase());

    // Compile the C ABI library into a static archive. It needs no C or C++
    // library, so no standard library is linked.
    let mut build = cc::Build::new();

    // Follow the Rust debug assertions, so that release builds drop assert,
    // the only use of libc.
    if env::var_os("CARGO_CFG_DEBUG_ASSERTIONS").is_none() {
        build.define("NDEBUG", None);
    }

    build
        .cpp(true)
        .cpp_link_stdlib(None)
        .std("c++17")
        .include("include")
        .define(&sampler_macro, "1");

    // Hide all symbols, so that they're private to any binary that links the
    // archive, such as a plugin, and separate copies can't bind to one another.
    // Stop the compiler adding calls to libc, such as memcpy for copy loops or
    // the stack protector, and to the C++ runtime. The flags are passed as is,
    // since flag_if_supported reads any compiler warning as unsupported.
    if !build.get_compiler().is_like_msvc() {
        build.flags([
            "-fvisibility=hidden",
            "-fno-builtin",
            "-fno-stack-protector",
            "-fno-exceptions",
            "-fno-rtti",
        ]);
    }

    build.file("src/oqmc_impl.cpp").compile("oqmc");

    println!("cargo:rerun-if-changed=src/oqmc_impl.cpp");
    println!("cargo:rerun-if-changed=include/oqmc");
}
