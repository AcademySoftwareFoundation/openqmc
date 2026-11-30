// SPDX-License-Identifier: Apache-2.0
// Copyright Contributors to the OpenQMC Project.

// Calls every function in the Rust API, with no unsafe code. Built as a
// separate project, this checks that OpenQMC works as a Cargo package
// dependency. Mirrors the C example in examples/cmake/cabi/main.c.

use std::process::ExitCode;

use openqmc::{Cache, Sampler};

fn check(failures: &mut u32, condition: bool, message: &str) {
    if !condition {
        println!("FAILED: {message}");
        *failures += 1;
    }
}

fn check_draws(failures: &mut u32, sampler: &Sampler) {
    let _: [u32; 4] = sampler.draw_sample_u32();
    let sample: [f32; 4] = sampler.draw_sample_f32();

    for value in sample {
        check(failures, (0.0..1.0).contains(&value), "sample in [0, 1)");
    }

    let _: [u32; 4] = sampler.draw_rnd_u32();
    let rnd: [f32; 4] = sampler.draw_rnd_f32();

    for value in rnd {
        check(failures, (0.0..1.0).contains(&value), "rnd in [0, 1)");
    }
}

fn main() -> ExitCode {
    let mut failures = 0;

    let name = openqmc::sampler_name();
    check(&mut failures, !name.is_empty(), "name is not empty");

    let cache = Cache::new();

    let mut sampler = cache.sampler(2, 3, 0, 0);
    check_draws(&mut failures, &sampler);

    sampler = sampler.new_domain(1);
    check_draws(&mut failures, &sampler);

    check_draws(&mut failures, &sampler.new_domain_split(2, 4, 3));
    check_draws(&mut failures, &sampler.new_domain_distrib(3, 1));
    check_draws(&mut failures, &sampler.new_domain_chain(4, 1));

    if failures > 0 {
        println!("{failures} check(s) failed for sampler '{name}'");
        return ExitCode::FAILURE;
    }

    println!("All checks passed for sampler '{name}'");
    ExitCode::SUCCESS
}
