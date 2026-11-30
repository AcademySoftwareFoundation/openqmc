// SPDX-License-Identifier: Apache-2.0
// Copyright Contributors to the OpenQMC Project.

//! Safe bindings to the OpenQMC sampler library, built from source through its
//! C ABI. The sampler is chosen at build time with a feature, defaulting to
//! `pmjbn`.
//!
//! ```
//! let cache = openqmc::Cache::new();
//! let pixel = cache.sampler(2, 3, 0, 0);
//! let sample: [f32; 2] = pixel.new_domain(0).draw_sample_f32();
//! ```

#![no_std]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec;
use core::ffi::CStr;
use core::marker::PhantomData;

/// Declarations matching `include/oqmc/oqmc_c.h`. Keep them in sync.
mod sys {
    use core::ffi::{c_char, c_int, c_void};

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct oqmc_sampler {
        storage: [u64; 2],
    }

    unsafe extern "C" {
        pub safe fn oqmc_sampler_name() -> *const c_char;
        pub safe fn oqmc_sampler_cache_size() -> usize;
        pub fn oqmc_sampler_initialise_cache(cache: *mut c_void);
        pub fn oqmc_sampler_create(
            x: c_int,
            y: c_int,
            frame: c_int,
            index: c_int,
            cache: *const c_void,
        ) -> oqmc_sampler;
        pub fn oqmc_sampler_new_domain(sampler: *const oqmc_sampler, key: c_int) -> oqmc_sampler;
        pub fn oqmc_sampler_new_domain_split(
            sampler: *const oqmc_sampler,
            key: c_int,
            size: c_int,
            index: c_int,
        ) -> oqmc_sampler;
        pub fn oqmc_sampler_new_domain_distrib(
            sampler: *const oqmc_sampler,
            key: c_int,
            index: c_int,
        ) -> oqmc_sampler;
        pub fn oqmc_sampler_new_domain_chain(
            sampler: *const oqmc_sampler,
            key: c_int,
            index: c_int,
        ) -> oqmc_sampler;
        pub fn oqmc_sampler_draw_sample_u(
            sampler: *const oqmc_sampler,
            size: c_int,
            sample: *mut u32,
        );
        pub fn oqmc_sampler_draw_sample_f(
            sampler: *const oqmc_sampler,
            size: c_int,
            sample: *mut f32,
        );
        pub fn oqmc_sampler_draw_rnd_u(sampler: *const oqmc_sampler, size: c_int, rnd: *mut u32);
        pub fn oqmc_sampler_draw_rnd_f(sampler: *const oqmc_sampler, size: c_int, rnd: *mut f32);
    }
}

/// Name of the sampler chosen at build time, such as "pmjbn".
pub fn sampler_name() -> &'static str {
    // The library returns a static, null terminated, ASCII name.
    let name = unsafe { CStr::from_ptr(sys::oqmc_sampler_name()) };
    name.to_str().unwrap()
}

/// Initialised cache, needed to create samplers.
///
/// Create one cache for the duration of the process and create all samplers
/// from it. The memory is freed when the cache is dropped, and samplers borrow
/// the cache so that they can't outlive it.
pub struct Cache(Box<[u32]>);

impl Cache {
    /// Allocate and initialise the cache.
    pub fn new() -> Self {
        // The cache holds tables of 32 bit integers.
        let size = sys::oqmc_sampler_cache_size();
        let mut data = vec![0u32; size.div_ceil(4)].into_boxed_slice();
        unsafe { sys::oqmc_sampler_initialise_cache(data.as_mut_ptr().cast()) };

        Cache(data)
    }

    /// Create a sampler for a pixel.
    ///
    /// For each pixel this is expected to be called once for each sample
    /// index. `index` must not be negative.
    pub fn sampler(&self, x: i32, y: i32, frame: i32, index: i32) -> Sampler<'_> {
        let raw = unsafe { sys::oqmc_sampler_create(x, y, frame, index, self.0.as_ptr().cast()) };
        Sampler {
            raw,
            cache: PhantomData,
        }
    }
}

impl Default for Cache {
    fn default() -> Self {
        Self::new()
    }
}

/// Sampler value for a domain, borrowing the cache it was created from.
///
/// A small value type, cheap to copy. Derive child domains with the
/// `new_domain` functions and draw up to 4 dimensions from each domain. See
/// the OpenQMC readme for the concepts behind domains and splitting.
#[derive(Clone, Copy)]
pub struct Sampler<'a> {
    raw: sys::oqmc_sampler,
    cache: PhantomData<&'a Cache>,
}

impl Sampler<'_> {
    fn wrap(&self, raw: sys::oqmc_sampler) -> Self {
        Sampler { raw, ..*self }
    }

    /// Derive an independent child domain. Keys must differ by at least one
    /// bit, but can be a simple incrementing sequence.
    pub fn new_domain(&self, key: i32) -> Self {
        self.wrap(unsafe { sys::oqmc_sampler_new_domain(&self.raw, key) })
    }

    /// Derive a child domain with a sample rate multiplied by a fixed `size`,
    /// calling once for each `index` in `0..size`. The result is locally and
    /// globally well distributed. `size` must be greater than zero, and `index`
    /// must not be negative.
    pub fn new_domain_split(&self, key: i32, size: i32, index: i32) -> Self {
        self.wrap(unsafe { sys::oqmc_sampler_new_domain_split(&self.raw, key, size, index) })
    }

    /// Derive a child domain with a sample rate multiplied by an adaptive
    /// amount, calling once for each `index`. The result is locally well
    /// distributed. `index` must not be negative.
    pub fn new_domain_distrib(&self, key: i32, index: i32) -> Self {
        self.wrap(unsafe { sys::oqmc_sampler_new_domain_distrib(&self.raw, key, index) })
    }

    /// Derive a child domain with a sample rate multiplied by an adaptive
    /// amount, calling once for each `index`. The result is globally well
    /// distributed. `index` must not be negative.
    pub fn new_domain_chain(&self, key: i32, index: i32) -> Self {
        self.wrap(unsafe { sys::oqmc_sampler_new_domain_chain(&self.raw, key, index) })
    }

    /// Draw `N` sample dimensions, uniform in [0, 1). `N` must be within 1 to 4.
    pub fn draw_sample_f32<const N: usize>(&self) -> [f32; N] {
        let mut out = [0.0; N];
        unsafe { sys::oqmc_sampler_draw_sample_f(&self.raw, N as i32, out.as_mut_ptr()) };
        out
    }

    /// Draw `N` sample dimensions, uniform in [0, 2^32). `N` must be within 1
    /// to 4.
    pub fn draw_sample_u32<const N: usize>(&self) -> [u32; N] {
        let mut out = [0; N];
        unsafe { sys::oqmc_sampler_draw_sample_u(&self.raw, N as i32, out.as_mut_ptr()) };
        out
    }

    /// Draw `N` pseudo random dimensions, uniform in [0, 1). Lower quality
    /// than `draw_sample_f32`, but fast and with little risk of bias. `N` must
    /// be within 1 to 4.
    pub fn draw_rnd_f32<const N: usize>(&self) -> [f32; N] {
        let mut out = [0.0; N];
        unsafe { sys::oqmc_sampler_draw_rnd_f(&self.raw, N as i32, out.as_mut_ptr()) };
        out
    }

    /// Draw `N` pseudo random dimensions, uniform in [0, 2^32). `N` must be
    /// within 1 to 4.
    pub fn draw_rnd_u32<const N: usize>(&self) -> [u32; N] {
        let mut out = [0; N];
        unsafe { sys::oqmc_sampler_draw_rnd_u(&self.raw, N as i32, out.as_mut_ptr()) };
        out
    }
}
