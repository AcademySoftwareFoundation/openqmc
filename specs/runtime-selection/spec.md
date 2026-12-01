# C ABI Runtime Sampler Selection

**Status: possible future extension, not planned.** This records the design
and what we found while building the C ABI (#95, #119), so the option stays
open.

The code below is an example implementation, not a finished one. It was
checked to compile against the C ABI as it stood when this spec was written,
but the library may have moved on by the time this is picked up, so check it
against the current `oqmc/oqmc_c.h` before relying on it.

## Today

The C ABI in `oqmc/oqmc_c.h` wraps one sampler, chosen when the
implementation is compiled: `OPENQMC_CABI_SAMPLER` in CMake, the `sampler`
option in Zig, and a feature in Rust. Every call is direct, there is no global
state, and only the selected sampler and its tables are linked.

## Extension

Compile every sampler into the library and pick one at startup, defaulting to
PmjBn when no selection is made. The value type, the existing functions, and
their behaviour stay the same. Every call dispatches through a single global
pointer to a table of function pointers held in read-only data.

Because it only adds to the API, already compiled binaries are unaffected.

## Selection API

The header gains one enumeration and one function:

```c
/// Sampler implementation.
typedef enum oqmc_sampler_type
{
	OQMC_SAMPLER_TYPE_PMJ,       ///< Low discrepancy pmj sequence.
	OQMC_SAMPLER_TYPE_PMJBN,     ///< Blue noise pmj variant.
	OQMC_SAMPLER_TYPE_SOBOL,     ///< Owen scrambled Sobol sequence.
	OQMC_SAMPLER_TYPE_SOBOLBN,   ///< Blue noise Sobol variant.
	OQMC_SAMPLER_TYPE_LATTICE,   ///< Rank one lattice sequence.
	OQMC_SAMPLER_TYPE_LATTICEBN, ///< Blue noise lattice variant.
} oqmc_sampler_type;

/// Select the sampler implementation for this process.
///
/// Optional; the default is pmjbn. Call at most once, at startup, before any
/// other API function and before starting any thread that uses the API.
/// Calling it later is undefined.
///
/// @param [in] type Implementation to select.
/// @return Zero on success, non-zero if the type is invalid.
OQMC_CABI int oqmc_sampler_select(oqmc_sampler_type type);
```

A consumer selecting by name, from a command line or a configuration file,
maps the string to an enumerator itself; `oqmc_sampler_select` validates the
result either way.

## Rules

- **Select at most once, at startup**, before any other call or thread.
  Sampler values carry no type, so a later select would reinterpret live
  values under a different layout. This is a precondition, in the same style
  as the rest of the library, not something the implementation detects.
- **One sampler per process.** Components sharing a library, such as plugins
  in a host process, must agree; `oqmc_sampler_name` lets them check. This is
  a permanent commitment of the design.
- **Enumerator values index the registry**, so new samplers are appended,
  never reordered. Reordering either is an ABI break.
- **Direct calls and no global state** stay properties of the compile time
  build, not guarantees of the API.

## Implementation

Templates generate the per-sampler code. A `Vtable` holds one slot per API
function, a `Thunks` template wraps one sampler behind the C signatures, and a
`constexpr` registry maps enumerators to tables.

`Vtable` slots match the C functions exactly, so each entry point forwards its
arguments unchanged:

```cpp
struct Vtable
{
	const char* name;
	size_t cacheSize;
	void (*initialiseCache)(void* cache);
	oqmc_sampler (*create)(int x, int y, int frame, int index,
	                       const void* cache);
	oqmc_sampler (*newDomain)(const oqmc_sampler* sampler, int key);
	oqmc_sampler (*newDomainSplit)(const oqmc_sampler* sampler, int key,
	                               int size, int index);
	oqmc_sampler (*newDomainDistrib)(const oqmc_sampler* sampler, int key,
	                                 int index);
	oqmc_sampler (*newDomainChain)(const oqmc_sampler* sampler, int key,
	                               int index);
	void (*drawSampleU)(const oqmc_sampler* sampler, int size,
	                    uint32_t* sample);
	void (*drawSampleF)(const oqmc_sampler* sampler, int size, float* sample);
	void (*drawRndU)(const oqmc_sampler* sampler, int size, uint32_t* rnd);
	void (*drawRndF)(const oqmc_sampler* sampler, int size, float* rnd);
};
```

`Thunks` is today's implementation with the sampler as a template parameter.
It keeps `copyBytes` in place of `memcpy`, so the library still needs no C
library, and `drawSample` and `drawRnd` gain the same template parameter. Two
static assertions per sampler make an oversized or over aligned sampler a
compile error.

```cpp
template <typename Sampler> struct Thunks
{
	static_assert(sizeof(Sampler) <= sizeof(oqmc_sampler),
	              "Sampler must fit within the value storage.");
	static_assert(alignof(Sampler) <= alignof(oqmc_sampler),
	              "Sampler alignment must not exceed the value alignment.");

	static Sampler load(const oqmc_sampler* sampler)
	{
		Sampler out;
		copyBytes(&out, sampler, sizeof(out));

		return out;
	}

	static oqmc_sampler store(const Sampler& sampler)
	{
		oqmc_sampler out{};
		copyBytes(&out, &sampler, sizeof(sampler));

		return out;
	}

	static void initialiseCache(void* cache)
	{
		Sampler::initialiseCache(cache);
	}

	static oqmc_sampler create(int x, int y, int frame, int index,
	                           const void* cache)
	{
		return store(Sampler(x, y, frame, index, cache));
	}

	static oqmc_sampler newDomain(const oqmc_sampler* sampler, int key)
	{
		return store(load(sampler).newDomain(key));
	}

	static void drawSampleF(const oqmc_sampler* sampler, int size,
	                        float* sample)
	{
		drawSample(load(sampler), size, sample);
	}

	// Remaining members follow the same pattern.
};
```

The registry is a compile time constant, so the tables live in read-only data
with no runtime initialisation. A static assertion keeps it in step with the
public enumeration:

```cpp
template <typename Sampler> constexpr Vtable makeVtable(const char* name)
{
	return Vtable{
	    name,
	    Sampler::cacheSize,
	    &Thunks<Sampler>::initialiseCache,
	    &Thunks<Sampler>::create,
	    &Thunks<Sampler>::newDomain,
	    // Remaining slots follow the same pattern.
	};
}

constexpr Vtable registry[] = {
    makeVtable<oqmc::PmjSampler>("pmj"),
    makeVtable<oqmc::PmjBnSampler>("pmjbn"),
    makeVtable<oqmc::SobolSampler>("sobol"),
    makeVtable<oqmc::SobolBnSampler>("sobolbn"),
    makeVtable<oqmc::LatticeSampler>("lattice"),
    makeVtable<oqmc::LatticeBnSampler>("latticebn"),
};

constexpr int registryCount = sizeof(registry) / sizeof(registry[0]);

static_assert(registryCount == OQMC_SAMPLER_TYPE_LATTICEBN + 1,
              "Registry and enumeration must match.");
```

The selection is one pointer, statically initialised to the default table.
It is written at most once, at startup, and only read after that, so there is
no data race and a plain pointer is enough. Every call pays one load and an
indirect call.

```cpp
const Vtable* active = &registry[OQMC_SAMPLER_TYPE_PMJBN];

OQMC_CABI int oqmc_sampler_select(oqmc_sampler_type type)
{
	if(type < 0 || type >= registryCount)
	{
		return 1;
	}

	active = &registry[type];

	return 0;
}
```

Every entry point then takes one shape:

```cpp
OQMC_CABI oqmc_sampler oqmc_sampler_new_domain(const oqmc_sampler* sampler,
                                               int key)
{
	return active->newDomain(sampler, key);
}
```

## Build Integration

One way to offer it alongside the compile time build is a seventh selection,
`OQMC_CABI_SAMPLER_RUNTIME`, which builds the registry in place of a single
sampler. It would be `RUNTIME` for `OPENQMC_CABI_SAMPLER` in CMake, and
`runtime` for the Zig option and the Rust feature.

The header can declare `oqmc_sampler_select` in every build. A compile time
build then implements it by accepting only its own sampler, so code that
calls it links against either build, and learns from the return value whether
the selection took effect.

## Adding a Sampler

Adding a new sampler needs the existing C++ header, plus two appended lines:
an enumerator in `oqmc_c.h`, and a registry entry in the implementation region
of `oqmc_c.h`.

```cpp
makeVtable<oqmc::MySampler>("my"),
```

The static assertion ties the two together, so forgetting one is a compile
error rather than drift.

## Usage Example

```c
/* Override the pmjbn default for this process. */
if(oqmc_sampler_select(OQMC_SAMPLER_TYPE_SOBOL) != 0)
{
	return 1;
}

void* cache = malloc(oqmc_sampler_cache_size());
oqmc_sampler_initialise_cache(cache);

const oqmc_sampler pixel = oqmc_sampler_create(x, y, frame, index, cache);
const oqmc_sampler camera = oqmc_sampler_new_domain(&pixel, 0);

float sample[2];
oqmc_sampler_draw_sample_f(&camera, 2, sample);

free(cache);
```

## Findings

The cost of the C boundary was measured against inlined C++. A unit is one
`create`, two `newDomain` and two `drawSample<2>`, 4.19 million units across a
shared library boundary. Figures are the ratio to the inlined C++ time, and
the range is the spread over repeated passes.

| Design | Sobol (8 bytes, compute bound) | PmjBn (16 bytes, table lookups) |
|---|---|---|
| Inlined C++ | 1.00x | 1.00x |
| Direct C calls | 1.82x to 1.93x | 2.01x to 2.04x |
| Batched, 64 indices per call | 1.23x to 1.32x | 1.13x to 1.16x |

- **The boundary is the cost, dispatch is not.** A table pointer in the value,
  a tag with a `switch`, and a tag with a table lookup all measured within
  noise of direct calls, because a call site in a render loop always takes
  the same branch, so the indirect call predicts correctly.
- **Runtime selection costs no measurable performance.**
- **Batching is the real gain**, an order of magnitude more than any dispatch
  choice, and batch entry points can be added later under either design.

Caveats: one machine, GCC `-O2`, x86-64 Linux, calls through the PLT. Absolute
timings drifted between sessions, so only comparisons within the same pass
are meaningful, and the batched row was a separate binary, which gives it an
unearned instruction cache advantage. Measure again before relying on the
numbers. A static library, or hidden visibility with direct binding, would
reduce the boundary cost equally for both designs.

## Trade-offs

| Concern | Compile time (today) | Runtime selection |
|---|---|---|
| Sampler selection | When the library is built | At startup |
| Selection from configuration | Requires a rebuild | Yes |
| Public header | Sampler API only | Plus type enumeration and select |
| Value size | 16 bytes, register return | 16 bytes, register return |
| Dispatch | Direct calls | One global table pointer, within noise |
| Code linked | Selected sampler only | All samplers and their tables |
| Global state | None | One pointer, written at startup |
| Prebuilt packaging | One package per sampler | One package |
| Edit sites per new sampler | One selection branch | One enumerator, one registry entry |

- Runtime selection suits deployments that ship one prebuilt binary to many
  consumers, such as system packages and central studio installs. Consumers
  that build the library themselves are better served by today's build.
- `oqmc_sampler_cache_size` depends on the selection. The PMJ caches include a
  512 KiB scratch buffer, so the size varies a lot between samplers.
- Replacing a non-default compile time build with a runtime build reverts to
  PmjBn until the application selects, which `oqmc_sampler_name` can check.

## Testing

Beyond the existing C ABI tests:

- **Selection**: an invalid type is rejected; with no select the API matches
  the C++ PmjBn sampler; after a select it matches the selected sampler.
- Selection is once per process, so tests covering more than one sampler run
  each sampler in its own process, for example by invoking the test binary
  once per sampler name.
