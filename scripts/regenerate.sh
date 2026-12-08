#!/bin/bash
#
# Regenerate src/cassandra.rs from cassandra.h.
#
# Usage: scripts/regenerate.sh [<path to a cassandra-cpp-driver checkout> <tag>]
#
# With arguments, the script first copies include/cassandra.h at <tag> from the
# driver checkout into ./cassandra.h. Without arguments, it uses ./cassandra.h
# as it is.
#
# The 1.x bindings are generated with bindgen 0.59.2, which produced the
# original file. Newer bindgen versions change the generated API (for example,
# they no longer derive Copy and Clone for opaque types), so do not use them
# for a 1.x release. Install it with:
#
#     cargo install bindgen --version 0.59.2 --locked
#
# bindgen 0.59.2 fails with libclang 16 or later. If your system libclang is
# newer, point LIBCLANG_PATH at a directory that contains libclang 14 or 15.
#
# Set BINDGEN to use a bindgen binary that is not on PATH.

set -euo pipefail

cd "$(dirname "$0")/.."

BINDGEN="${BINDGEN:-bindgen}"
BINDGEN_VERSION=0.59.2

if [ $# -eq 2 ]; then
    git -C "$1" show "$2:include/cassandra.h" > cassandra.h
elif [ $# -ne 0 ]; then
    echo "Usage: $0 [<driver checkout> <tag>]" >&2
    exit 1
fi

if ! "$BINDGEN" --version | grep -qx "bindgen $BINDGEN_VERSION"; then
    echo "Expected bindgen $BINDGEN_VERSION, found: $("$BINDGEN" --version)" >&2
    exit 1
fi

"$BINDGEN" \
    --no-layout-tests \
    --size_t-is-usize \
    --blocklist-type=max_align_t \
    --rustified-enum='.*' \
    --output=src/cassandra.rs \
    cassandra.h

rustfmt --edition 2021 src/cassandra.rs
