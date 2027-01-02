#!/bin/bash
# m.sh [filter]: builds the working tree and runs choker tests
cd ${D:-/home/user/ruins-of-dawn}; S=/tmp/claude-0/s/582567604436/scratchpad
export CARGO_TARGET_DIR=${T:-$S/tgt} CARGO_PROFILE_RELEASE_LTO=off CARGO_INCREMENTAL=1
cargo test --release --lib --locked ${1:-zz_measure} -- --nocapture 2>&1 | grep -v "Compiling\|Finished\|Running\|^$"
