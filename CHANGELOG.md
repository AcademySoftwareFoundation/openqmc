# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- GPU coverage on the CI pipeline, restored using ASWF hosted T4 runners.
- A C ABI in `oqmc/oqmc_c.h` for using the samplers from C and other languages. Enable `OPENQMC_BUILD_CABI` to build the `liboqmc` library, exported as `OpenQMC::CABI`, which links no other libraries.
- `OPENQMC_CABI_SAMPLER`, `OPENQMC_CABI_SHARED_LIB` and `OPENQMC_CABI_FORCE_PIC` CMake options, which set the sampler wrapped by `liboqmc` and its library type.
- A Zig package for Zig 0.17, which builds `liboqmc` without CMake, including for freestanding targets such as `wasm32-freestanding`.
- An `openqmc` Rust package, a safe Rust API over the C ABI that builds `liboqmc` without CMake.
- Prebuilt `liboqmc` archives on each GitHub release, for each sampler on Linux, macOS and Windows (x86_64 and aarch64), and freestanding WASM.
- `OQMC_ASSERT` in `oqmc/debug.h`, used by the library in place of `assert`. It checks nothing where no C library is available, such as on freestanding targets.
- `just format` and `just lint` recipes for fixing formatting and checking for linting errors.

### Changed

- Migrated from C++14 to C++17. The minimum VFX Reference Platform is now CY2021, and the minimum NVCC version is 11. Blue noise tables are now `inline constexpr`, so header-only installs no longer duplicate table data across compilation units.
- Sped up scalar paths of `oqmc::sobolReversedIndex` using the construction method from Ahmed 2024.
- `oqmc::stochasticPmjInit` takes a scratch buffer from the caller rather than allocating one, so the library needs no heap allocation from the C standard library. The `oqmc::PmjSampler` and `oqmc::PmjBnSampler` caches grow by 512 KiB to hold it.
- Library headers include `<stdint.h>` and `<stddef.h>` in place of `<cstdint>` and `<cstddef>`. Code that relied on them for `std::uint32_t` and similar, or `std::size_t`, now needs to include `<cstdint>` or `<cstddef>` itself.
- Replaced the classic Sobol direction matrices behind `oqmc::SobolSampler` and `oqmc::SobolBnSampler` with the SZ sequence construction from Ahmed et al. 2025. Dimensions 0 and 1 are unchanged and the blue noise tables still apply, but dimensions 2 and 3 produce different values. `oqmc::sobolReversedIndex` becomes `oqmc::szReversedBasis`, joined by `oqmc::szToReversed` which takes the index in its natural bit order.

### Deprecated
### Removed

- Removed the SSE, AVX and Neon implementations of `oqmc::sobolReversedIndex`, leaving a single closed form evaluation on the CPU alongside the dedicated GPU variant. The `OPENQMC_ARCH_TYPE` build option and `oqmc/arch.h` remain for now.
- Removed the binary library variant and its `OPENQMC_ENABLE_BINARY`, `OPENQMC_SHARED_LIB` and `OPENQMC_FORCE_PIC` options. The header-only library is now equivalent, so remove these options.
- Removed `oqmc/unused.h` and `OQMC_MAYBE_UNUSED`. Use the C++17 `[[maybe_unused]]` attribute instead.

### Fixed

- Improve quality of uniform float distribution in `oqmc::uintToFloat`.
- Set the CMake, Zig and Cargo package versions to the release version. They were `0.1.0`, so `find_package(OpenQMC 0.7)` failed.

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
