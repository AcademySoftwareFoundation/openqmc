# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- GPU coverage on the CI pipeline is restored using ASWF hosted T4 runners, building the tools as CUDA and validating device results against CPU reference data.
- A C ABI in `oqmc/oqmc_c.h` for using the samplers from C, and other languages with a C foreign function interface. The optional `liboqmc` library is built with the `OPENQMC_BUILD_CABI` CMake option and exported as `OpenQMC::CABI`, wrapping the sampler set by `OPENQMC_CABI_SAMPLER`. `OPENQMC_CABI_SHARED_LIB` and `OPENQMC_CABI_FORCE_PIC` select the library type, and the library links no other libraries.
- C ABI coverage on the CI pipeline, testing the C ABI against the C++ API for every sampler, checking a release build of the library links nothing, and building a downstream C example.
- A Zig package for using the samplers from Zig 0.17, building `liboqmc` from source without CMake. Its `oqmc` module is translated from `oqmc/oqmc_c.h`, so no hand written bindings are needed. The `sampler` option sets the sampler wrapped by the library, and the `shared` option builds a shared library for C and C++ users. The library needs no C or C++ library, so it also builds for freestanding targets, such as `wasm32-freestanding`.
- Zig coverage on the CI pipeline, checking the formatting of Zig files, building a downstream Zig example, and running a downstream `wasm32-freestanding` example with Wasmtime, which the development environment now provides.
- An `openqmc` Rust package for using the samplers from Rust, building `liboqmc` from source without CMake. It wraps the C ABI in a safe Rust API, so no `unsafe` code is needed. The `pmj`, `pmjbn`, `sobol`, `sobolbn`, `lattice` and `latticebn` features set the sampler wrapped by the library, defaulting to `pmjbn` when none is enabled.
- Rust coverage on the CI pipeline, checking the formatting of Rust files and building a downstream Rust example. The development environment now provides the Rust toolchain.
- `OQMC_ASSERT` in `oqmc/debug.h`, which the library uses in place of `assert`. It uses `assert` from the C library where one is available, and otherwise, such as on freestanding targets, checks nothing.
- `just format` and `just lint` recipes, which fix formatting and check for linting errors with the scripts in `scripts/`.

### Changed

- Migrated the project from C++14 to C++17, moving the minimum supported VFX Reference Platform from CY2018 to CY2021, and the minimum NVCC version from 10 to 11. Blue noise tables are now `inline constexpr`, so header-only installs no longer duplicate table data across compilation units.
- Sped up scalar paths of `oqmc::sobolReversedIndex` using the construction method from Ahmed 2024.
- Changed `oqmc::stochasticPmjInit` to take a caller-provided scratch buffer in place of allocating one, so the library needs no heap allocation. The cache of `oqmc::PmjSampler` and `oqmc::PmjBnSampler` grows by 512 KiB to hold it. Also replaced `std::memcpy` with plain copy loops, and built `liboqmc` with flags that stop the compiler adding calls of its own, so release builds of `liboqmc` no longer link the C standard library, except on macOS where every dynamic library links `libSystem`.
- The format and lint scripts now also check C source files.
- The library headers now include the C headers `<stdint.h>` and `<stddef.h>` in place of `<cstdint>` and `<cstddef>`, as compilers provide them even on freestanding targets. The types are unchanged, but code that relied on the library headers for `std::uint32_t`, `std::uint16_t`, `std::uint64_t` or `std::size_t` now needs to include `<cstdint>` or `<cstddef>` itself.
- Replaced the classic Sobol direction matrices behind `oqmc::SobolSampler` and `oqmc::SobolBnSampler` with the SZ sequence construction from Ahmed et al. 2025. Dimensions 0 and 1 are unchanged and the blue noise tables still apply, but dimensions 2 and 3 produce different values. `oqmc::sobolReversedIndex` becomes `oqmc::szReversedBasis`, joined by `oqmc::szToReversed` which takes the index in its natural bit order.

### Deprecated
### Removed

- Removed the SSE, AVX and Neon implementations of `oqmc::sobolReversedIndex`, leaving a single closed form evaluation on the CPU alongside the dedicated GPU variant. The `OPENQMC_ARCH_TYPE` build option and `oqmc/arch.h` remain for now.
- Removed the binary library variant and its `OPENQMC_ENABLE_BINARY`, `OPENQMC_SHARED_LIB` and `OPENQMC_FORCE_PIC` CMake options. C++17 `inline` variables make the header-only install equivalent, so downstream projects using these options should simply remove them.
- Removed the `oqmc/unused.h` header and its `OQMC_MAYBE_UNUSED` macro, which existed only because C++14 had no standard way to mark a symbol as possibly unused. Downstream projects using it should switch to the C++17 `[[maybe_unused]]` attribute.

### Fixed

- Improve quality of uniform float distribution in `oqmc::uintToFloat`.

### Security

## [0.7.1] - 2025-08-23

### Added

- SVG formated version of the logo to the images folder.

### Changed

- Update org name to AcademySoftwareFoundation.
- Add back per-frame randomization to sampler state.

## [0.7.0] - 2025-03-15

### Added

- Documentation and comments to track the generation and use of Sobol matrices.

### Fixed

- Docker developement environments now correctly forward the port for Jupyter Notebooks.

### Removed

- Temporal axis from blue noise variants, moving from STBN to SBN methods.

## [0.6.0] - 2024-08-04

### Added

- New `oqmc::SamplerInterface::newDomainChain()` function is a shorthand for two `oqmc::SamplerInterface::newDomain()`.
- Support and documentation for using Docker Compose to set up a development environment.

## [0.5.0] - 2024-05-05

### Added

- Initial support for Microsoft Windows OS has been added and is now supported on the CI. Details in the documentation.
- New integer range based variants of both `oqmc::SamplerInterface::drawSample()` and `oqmc::SamplerInterface::drawRnd()`.

### Changed

- Samplers no longer have an upper index limit of 2^16 and can take any positive integer on construction or when splitting.
- Simplified the API, updating `oqmc::SamplerInterface::newDomainDistrib()` and `oqmc::SamplerInterface::newDomainSplit()`.

### Removed

- Due to the changes above, the `oqmc::SamplerInterface::nextDomainIndex()` has been removed. Usage info in the documentation.

## [0.4.0] - 2024-01-30

### Changed

- Improvements to the trace tool, aimed at making the API calls clearer when used as an example.

## [0.3.0] - 2022-11-30

### Added

- Support default construction in the sampler interface to allow for placeholder objects.

## [0.2.0] - 2022-11-22

### Changed

- Respect LIBDIR CMake setting when installing CMake config files.
