# OQMC Sampler C ABI Specification

## Goal

Provide a stable C ABI for the OpenQMC sampler library that:

1. Preserves header-only, fully-inlined C++ usage for HPC.
2. Exposes a clean C API for cross-language FFI.
3. Minimises contributor boilerplate.
4. Supports easy sampler selection.

Two designs are described. Both expose the **same generic C API**, defined
below; they differ only in when the sampler implementation is selected.
Option A selects when the implementation is compiled and is the plan. Option B
selects once at startup and is a possible future extension; it is a strict
superset of Option A's API and is documented so that decisions made now keep
it possible. Full detail lives in [optiona.md](optiona.md) and
[optionb.md](optionb.md).

## Prerequisites

The C++14 to C++17 migration and the removal of the `OPENQMC_ENABLE_BINARY`
CMake option are complete. This spec introduces a new `OPENQMC_BUILD_CABI`
CMake option for the C ABI library build.

## Design Constraints

Both designs share these constraints.

- **Samplers are small value types** (8 or 16 bytes), trivially copyable, and
  frequently copied in HPC hot paths. The C wrapper must store the sampler
  **by value** (no heap allocation) so copies remain cheap.
- **Each sampler has a static `cacheSize`** and `initialiseCache()`. The cache
  is allocated externally, owned by the caller, and passed into the
  constructor.
- **The C API wraps the real `SamplerInterface<Impl>`**: the parametrised
  constructor, the four domain derivation functions, and the draw functions
  templated on size with `uint32_t` and `float` outputs.
- **C++17** minimum standard for the implementation, **C11** for the public
  header.
- **CPU only**: the C ABI carries no GPU annotations.

## Existing Samplers

| Header         | Impl Type       | C++ Alias          | Size (bytes) | Alignment |
|----------------|-----------------|--------------------|--------------|-----------|
| `pmj.h`        | `PmjImpl`       | `PmjSampler`       | 16           | 8         |
| `pmjbn.h`      | `PmjBnImpl`     | `PmjBnSampler`     | 16           | 8         |
| `sobol.h`      | `SobolImpl`     | `SobolSampler`     | 8            | 4         |
| `sobolbn.h`    | `SobolBnImpl`   | `SobolBnSampler`   | 16           | 8         |
| `lattice.h`    | `LatticeImpl`   | `LatticeSampler`   | 8            | 4         |
| `latticebn.h`  | `LatticeBnImpl` | `LatticeBnSampler` | 16           | 8         |

Samplers without a cache pointer (Sobol, Lattice) are 8 bytes. Samplers with a
cache pointer (Pmj, and all blue noise variants) are 16 bytes.

## Naming Conventions

| Domain           | Convention                          | Example                               |
|------------------|-------------------------------------|---------------------------------------|
| C++ types        | `UpperCamelCase`                    | `PmjBnSampler`                        |
| C++ member funcs | `lowerCamelCase`                    | `drawSample()`, `cacheSize`           |
| C structs/funcs  | `lower_snake_case` + `oqmc_` prefix | `oqmc_sampler`, `oqmc_sampler_create` |
| Macros           | `ALL_CAPS` + `OQMC_` prefix         | `OQMC_CABI_SAMPLER_PMJBN`             |

## File Structure

Both options use the same files. The existing per-sampler headers remain
unchanged and remain the primary interface for C++ users.

| File                          | Purpose                                     |
|-------------------------------|---------------------------------------------|
| `include/oqmc/*.h` (existing) | C++ header-only library, unchanged          |
| `include/oqmc/oqmc_c.h` (new) | C11 declarations, then the C++17 implementation behind `OQMC_IMPLEMENTATION` |
| `src/oqmc_impl.cpp` (new)     | Two lines: defines `OQMC_IMPLEMENTATION` and includes the header |

Included normally, `oqmc_c.h` is a pure C11 header. Included with
`OQMC_IMPLEMENTATION` defined, in exactly one C++17 translation unit, it also
emits the implementation. `src/oqmc_impl.cpp` is that translation unit for the
`liboqmc` build, and an integrator who wants to compile the implementation
themselves writes the same two lines in their own project.

## The C API

One opaque value type and one set of symbols, identical under both options.

```c
/// Sampler value.
///
/// A trivially copyable value type. Copy it by assignment, pass it by
/// pointer, store it in arrays. There is no destroy function; a sampler owns
/// no resources.
typedef struct oqmc_sampler
{
	uint64_t storage[2];
} oqmc_sampler;
```

Storage is **16 bytes**, the size of the largest sampler. Declaring it as an
array of `uint64_t` gives 8 byte alignment without `<stdalign.h>`; the size is
a multiple of the alignment, so every element of an array is itself aligned,
and 16 divides a cache line. A 16 byte struct is returned in two registers
under the System V AMD64 and AArch64 conventions (Windows x64 returns any
struct over 8 bytes through a hidden pointer regardless).

There is deliberately no growth headroom. A sampler larger than 16 bytes is an
ABI break, but the library's own design doctrine (see *Passing and packing
samplers* in `sampler.h`) already commits to samplers of at most 16 bytes, and
a static assertion in the implementation makes an oversized sampler a compile
error. Reserving space would give up register return to hold bytes the C++
library has promised never to need.

### Functions

Samplers are taken by pointer and returned by value. Self assignment is safe,
so a caller may walk a chain with `s = oqmc_sampler_new_domain(&s, key)`. The
`size` parameter of the draw functions is the number of dimensions, valid
range 1 to 4, and the caller provides an output array of at least `size`
elements. The ranged integer overloads of the C++ API can be added later.

| Symbol | Signature |
|---|---|
| `oqmc_sampler_name` | `const char* oqmc_sampler_name(void)` |
| `oqmc_sampler_cache_size` | `size_t oqmc_sampler_cache_size(void)` |
| `oqmc_sampler_initialise_cache` | `void oqmc_sampler_initialise_cache(void* cache)` |
| `oqmc_sampler_create` | `oqmc_sampler oqmc_sampler_create(int x, int y, int frame, int index, const void* cache)` |
| `oqmc_sampler_new_domain` | `oqmc_sampler oqmc_sampler_new_domain(const oqmc_sampler* sampler, int key)` |
| `oqmc_sampler_new_domain_split` | `oqmc_sampler oqmc_sampler_new_domain_split(const oqmc_sampler* sampler, int key, int size, int index)` |
| `oqmc_sampler_new_domain_distrib` | `oqmc_sampler oqmc_sampler_new_domain_distrib(const oqmc_sampler* sampler, int key, int index)` |
| `oqmc_sampler_new_domain_chain` | `oqmc_sampler oqmc_sampler_new_domain_chain(const oqmc_sampler* sampler, int key, int index)` |
| `oqmc_sampler_draw_sample_u` | `void oqmc_sampler_draw_sample_u(const oqmc_sampler* sampler, int size, uint32_t* sample)` |
| `oqmc_sampler_draw_sample_f` | `void oqmc_sampler_draw_sample_f(const oqmc_sampler* sampler, int size, float* sample)` |
| `oqmc_sampler_draw_rnd_u` | `void oqmc_sampler_draw_rnd_u(const oqmc_sampler* sampler, int size, uint32_t* rnd)` |
| `oqmc_sampler_draw_rnd_f` | `void oqmc_sampler_draw_rnd_f(const oqmc_sampler* sampler, int size, float* rnd)` |

`oqmc_sampler_name` returns the name of the implementation behind the API,
which Option A fixes at compile time and Option B at select time, so an
application can verify it is running the sampler it expects.

### Guarantees

These are the properties a foreign-language binding may rely on. Static
assertions in the implementation enforce them.

- `sizeof(oqmc_sampler) == 16` and `alignof(oqmc_sampler) == 8`.
- The value is trivially copyable and has no invariants beyond its bytes. A
  binding may treat it as a plain `Copy` type (Rust) or `extern struct`
  (Zig) and pass it by value.
- No initialisation or finalisation is needed for sampler values.
- No function touches global state. Any number of threads may call the API
  concurrently on distinct or shared sampler values.
- Sample output is identical across the scalar, SSE, AVX and ARM builds of
  the implementation for a given sampler. A change that alters output is a
  version change of the library, not a build configuration.

## Option A: Compile Time Selection

Full detail in [optiona.md](optiona.md).

The implementation is chosen by a preprocessor definition when the
translation unit defining `OQMC_IMPLEMENTATION` is compiled. One sampler
exists per build; only its code and data tables are linked; every call is
direct.

```c
/* Sampler chosen when the implementation was compiled. */
oqmc_sampler s = oqmc_sampler_create(x, y, frame, index, cache);
```

OpenQMC compiles that translation unit into `liboqmc` and distributes it.
Changing sampler means recompiling one translation unit with a different
definition. Because the implementation is in the header, an integrator can
opt in to compiling it within their own build instead, choosing the sampler
per binary.

## Option B: Runtime Selection (future extension)

Full detail in [optionb.md](optionb.md). Not part of the initial
implementation.

All samplers are compiled into the library. The application selects one at
startup, defaulting to PmjBn if no selection is made. Every call then
dispatches through a single global table pointer.

```c
/* Sampler chosen once at startup. */
oqmc_sampler_select(OQMC_SAMPLER_TYPE_SOBOL);

oqmc_sampler s = oqmc_sampler_create(x, y, frame, index, cache);
```

One prebuilt binary serves every consumer, and the sampler can come from a
configuration file without a rebuild.

## Measurements

The cost of the C boundary and of dispatch was measured against the inlined
C++ library. The workload is 4.19 million units, each unit being one `create`,
two `newDomain` calls, and two `drawSample<2>` calls, with all calls crossing
a real shared library boundary. Figures are the ratio to the inlined C++ time,
and the range is the spread over repeated passes.

| Design | Sobol (8 bytes, compute bound) | PmjBn (16 bytes, table lookups) |
|---|---|---|
| Inlined C++ (header-only) | 1.00x | 1.00x |
| Monomorphic symbols (Option A) | 1.82x to 1.93x | 2.01x to 2.04x |
| Batched, 64 indices per call | 1.23x to 1.32x | 1.13x to 1.16x |

Three dispatch strategies for Option B were also measured: a table pointer in
the value, a tag with a `switch`, and a tag with a table lookup. All differed
from the monomorphic build by less than the pass-to-pass spread, so their
rows are omitted.

Three conclusions:

1. **The boundary is the cost, dispatch is not.** A call site in a render loop
   is monomorphic, so the indirect branch predicts correctly after the first
   iteration. C consumers have no header-only fallback, so the roughly 2x
   boundary is the defining performance characteristic of the C path under
   either option.
2. **The options do not differ on performance.** The direct call Option A
   retains measures as noise against Option B's dispatch.
3. **Batching is the real leverage**, an order of magnitude more than any
   dispatch choice. Batch entry points can be added later without breaking the
   ABI under either option.

Caveats: figures come from a single machine using GCC at `-O2` on x86-64
Linux, with cross library calls resolved through the PLT. Absolute timings
drifted between sessions, so only same-pass comparisons are meaningful, and
the batched row was measured in a separate binary from the others, which
gives it an unearned instruction cache advantage. Re-measure before relying
on the absolute penalties. A static library build, or hidden
visibility with direct binding, would reduce the boundary cost equally for
both options.

## Comparison

| Concern | Option A | Option B |
|---|---|---|
| Sampler selection | When the library is built | At startup |
| Selection from configuration | Requires a rebuild | Yes |
| Public header | Generic API only | Generic API plus type enum and select |
| Value size | 16 bytes, register return | 16 bytes, register return |
| Dispatch | Direct calls | One global table pointer, within noise |
| Code linked | Selected sampler only | All samplers and their data tables |
| Global state | None | One pointer, written at startup |
| Samplers per process | One, fixed at build | One, chosen at startup |
| Prebuilt packaging | One package per sampler | One package |
| Edit sites per new sampler | One selection branch | One enum entry, one registry entry |

Both options present the same sampler API, so the choice does not affect
calling code, only how a deployment selects the implementation. Consumers that
link the distributed `liboqmc`, or compile the implementation into their own
build, are served by Option A: no global state, no ordering rules, and only the selected
sampler is linked. Deployments that ship one prebuilt binary to many
consumers, such as system packages and central studio installs, are better
served by Option B: one artifact, with the sampler chosen from configuration.
Under either option a process holds exactly one sampler implementation, which
matches the intended use.

## Suggested Roadmap

Option B is a strict superset of Option A's surface: the value layout and
every symbol are identical, and B adds only the type enumeration and select.
Option A can therefore ship first, with Option B added later as a
compile time feature, and the addition is API only, so already compiled
binaries are unaffected. Two things keep that door open: a non-default
Option A build replaced by an Option B build reverts to the pmjbn default
until it selects, which `oqmc_sampler_name` can check; and Option A's direct
calls and absence of global state must remain documented as properties of
the build, not guarantees of the API.

## Runtime Dependencies

A C consumer should be able to link the C ABI library with a C toolchain
alone. Linking it today leaves two unresolved symbols, `operator new[]` and
`operator delete[]` (`_Znam`, `_ZdaPv`), with a single source: `stochastic.h`
allocates a scratch buffer with `new std::uint32_t[nsamples][2]`, reached
through PMJ cache initialisation.

Replacing that allocation with `std::malloc` and `std::free` removes the last
C++ runtime dependency. The buffer needs no construction, and allocation
failure changing from a thrown exception to a null pointer suits the assertion
based precondition style used throughout the library. This was verified: with
that single change, a C executable linked against the C ABI library depends on
`libc.so.6` alone, with no `libstdc++` and no `libgcc_s`, and sampler output
is unchanged. The change should land alongside the C ABI so that C consumers
never acquire a transitive C++ runtime.

Removing the remaining libc use (`memcpy`, `assert`, and the `malloc` above),
so the implementation could be compiled freestanding, is a possible future
effort and out of scope here.

Since then, the `malloc` has been removed: `stochasticPmjInit` takes a
caller-provided scratch buffer, which the PMJ samplers hold in their cache.
The cache grows by 512 KiB, used only during initialisation. The `memcpy`
calls have also been replaced by plain copy loops, so the library no longer
links libc, except for `assert` in Debug builds and on macOS, where every
dynamic library must link `libSystem`. The library headers also now use the
C headers `<stdint.h>` and `<stddef.h>`, which compilers provide everywhere,
and `OQMC_ASSERT` in place of `assert`, so the library builds for freestanding
targets such as `wasm32-freestanding`.

## Build Integration

```cmake
option(OPENQMC_BUILD_CABI "Build the C ABI library.")
```

When enabled, `src/oqmc_impl.cpp` is compiled into a shared or static library,
selected by the `OPENQMC_CABI_SHARED_LIB` and `OPENQMC_CABI_FORCE_PIC` options.
These follow the `OPENQMC_SHARED_LIB` and `OPENQMC_FORCE_PIC` options that were
removed with the C++17 migration, scoped to the C ABI library. The `oqmc_c.h`
header installs with the other public headers regardless of the option. The
compiled target is exported as a separate CMake target, `OpenQMC::CABI`, that
does not propagate `cxx_std_17`, so a C only downstream project can consume it
without a C++ toolchain requirement. Both libraries are built with hidden
symbol visibility, so the static library's symbols stay private to any binary
that links it, and the shared library exports only the C ABI functions.
The library links nothing, except libc in Debug builds and on macOS, and
compiles with `-fno-builtin`, `-fno-stack-protector`, `-fno-exceptions` and
`-fno-rtti`, so the compiler adds no calls into libc or the C++ runtime.

## Testing

Two test targets are needed under either option, because they check different
things:

- **`examples/cmake/cabi/main.c`** — the downstream C example, a separate C
  only CMake project built by CI as C11 with strict warnings, and linked
  against the installed C ABI library and nothing else. This is the only test
  that proves the header is valid C and that the symbols link from C.
- **`src/tests/oqmc_c.cpp`** — a GoogleTest target that includes both
  `oqmc/oqmc_c.h` and the C++ headers, verifying the C results bit for bit
  against the equivalent `SamplerInterface` calls: `create`, all four domain
  derivations, and all draw functions at every size in 1 to 4, plus value
  semantics and self assignment.

Each option document adds the tests specific to its selection mechanism.

## Planned Language Support

The C ABI is part of a broader strategy to expose OpenQMC to multiple
languages:

- **C++** — header-only (existing library, unchanged).
- **C** — via the C ABI defined in this spec.
- **Zig** — via the C ABI (first-class C interop via `@cImport`).
- **Rust** — via the C ABI (`bindgen` on the C header, plus link).
- **Python** — via nanobind, binding directly to the C++ API (separate effort,
  not through the C ABI).
