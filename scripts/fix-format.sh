#!/usr/bin/env bash

# SPDX-License-Identifier: Apache-2.0
# Copyright Contributors to the OpenQMC Project.

clang-format --version
git ls-files | grep -E '\.(c|cpp|h)$' | xargs clang-format -i

ruff --version
git ls-files | grep -E '\.(py)$' | xargs ruff format --quiet

zig version
git ls-files | grep -E '\.(zig|zon)$' | xargs zig fmt

rustfmt --version
git ls-files | grep -E '\.(rs)$' | xargs rustfmt --edition 2024
