# AGENTS.md

OpenQMC is a header-only C++17 library for Quasi-Monte Carlo (QMC) sampling in
graphics. It has no STL or other dependencies and runs on CPU and GPU.

## Environment

You're already inside the development environment, so don't run `nix develop`
or install anything. If a tool is missing, ask the user.

## Workflow

Follow [CONTRIBUTING.md](CONTRIBUTING.md). In short:

- Keep changes small and simple. Make only the changes the task at hand needs.
- Keep `AGENTS.md` and other markdown up to date as you change the repo.
- New public functions need unit tests and, for distributions, statistical
  tests.
- Public API needs Doxygen comments. Other comments explain why, not how.
- New files need the SPDX license header.
- Record user-facing changes under Unreleased in `CHANGELOG.md`.
- Commit with `git commit --signoff`. Write a subject of 50 characters or
  fewer in the imperative, then a paragraph on why and one on how, wrapped at
  72. Add AI attribution as below.

## AI policy

Follow the [AI policy](AI_POLICY.md). In short:

- Add an `Assisted-by: Tool / Model` line to commit messages and PR
  descriptions, such as `Assisted-by: Claude Code / claude-opus-5-5`. In a
  commit message, put it after a blank line and before `Signed-off-by`, not
  as the last line.
- Don't comment on, approve, or merge issues and PRs on your own.

## Library

- Headers are in `include/oqmc`. `oqmc.h` includes every sampler, and
  `oqmc::PmjBnSampler` is the default. All samplers share `SamplerInterface`
  in `sampler.h`.
- To build on freestanding targets, use `OQMC_ASSERT` (`debug.h`), not
  `assert`, and `<stdint.h>` and `<stddef.h>` with unqualified types.
- Mark functions that run on GPU with `OQMC_HOST_DEVICE` (`gpu.h`).
- `oqmc_c.h` is the C ABI, built as `liboqmc`, which must link nothing, not
  even libc. Keep the Rust bindings (`src/lib.rs`) in sync with it.

## Layout

- `src/tests`: one test file per header. Register new files in
  `src/tests/CMakeLists.txt`.
- `src/tools`: utility library used for Notebooks.
- `examples`: CMake, Zig, Wasm and Rust examples, built in CI.
- `.paths` in `build.zig.zon` and `include` in `Cargo.toml` list the files in
  each package. Keep them up to date.

## Commands

Use `just`. Run `just help` to list recipes.

```bash
just setup           # configure build/ (Debug, -Werror, tests and tools)
just build [target]  # build all, or one target such as tests
just test            # build and run tests
just format          # format C++, Python, Zig and Rust
just lint            # lint, after just setup
just docs            # build the Doxygen API reference
just set OPT VAL     # set a CMake option
just clean           # remove build outputs
```

`just format` and `just lint` only check files tracked by git, so `git add`
new files first.

## More information

- `README.md`: API, concepts, building, and testing.
- `RELEASE.md`: release process.
