#!/usr/bin/env bash

# SPDX-License-Identifier: Apache-2.0
# Copyright Contributors to the OpenQMC Project.

# Check that a Release build of the shared C ABI library links and imports
# nothing, so that consumers don't acquire dependencies such as libc or the C++
# runtime, and that it exports only the C ABI functions. Debug builds link libc
# for assert, so aren't checked. The LLVM tools read both ELF and Mach-O, so the
# same commands work on Linux and macOS.

set -eo pipefail

# Libraries the library may link. macOS requires libSystem.
allowed_libraries='^/usr/lib/libSystem\.B\.dylib$'

# Symbols the library may import. The macOS lazy binding helper may appear even
# with nothing to bind.
allowed_symbols='^dyld_stub_binder$'

# Number of functions in the C ABI. Update when the API changes.
export_count=12

if llvm-readobj --file-header "$1" | grep -q '^Format: elf'; then
	elf=1
fi

size=$(du -h "$1" | cut -f1)
libraries=$(llvm-readobj --needed-libs "$1" | awk '/^\]/{f=0} f{print $1} /^NeededLibraries/{f=1}' | grep -v -F "$(basename "$1")" || true)
exports=$(llvm-nm ${elf:+--dynamic} -g --defined-only "$1" | awk '$2 == "T" {print $3}')
imports=$(llvm-nm ${elf:+--dynamic} -g --undefined-only "$1" | awk '{print $NF}')

echo "Size of $1:"
echo "${size:-(none)}"
echo
echo "Libraries of $1:"
echo "${libraries:-(none)}"
echo
echo "Exports of $1:"
echo "${exports:-(none)}"
echo
echo "Imports of $1:"
echo "${imports:-(none)}"
echo

status=0

echo "Test result:"

if echo "$libraries" | grep -q -v -E "$allowed_libraries|^$"; then
	echo "Error: found a linked library."
	status=1
fi

if [ "$(echo "$exports" | grep -c .)" -ne "$export_count" ]; then
	echo "Error: expected $export_count exported symbols."
	status=1
fi

if echo "$exports" | grep -q -v -E "oqmc|^$"; then
	echo "Error: found an exported symbol that is not part of the C ABI."
	status=1
fi

if echo "$imports" | grep -q -v -E "$allowed_symbols|^$"; then
	echo "Error: found an imported symbol."
	status=1
fi

if [ "$status" -eq 0 ]; then
	echo "All checks passed."
fi

exit $status
