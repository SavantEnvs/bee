#!/usr/bin/env bash
#
# mayhem/build.sh — build this repo's cargo-fuzz target(s) as sanitized libFuzzer
# binaries (OSS-Fuzz Rust path: cargo-fuzz + ASan via RUSTFLAGS). EDIT per repo.
#
# Runs inside the commit image (RUST mayhem/Dockerfile) as `mayhem` in /mayhem.
# The Rust toolchain + cargo registry live at $CARGO_HOME=/opt/toolchains/rust/cargo
# (pinned by the Dockerfile ENV — absolute, $HOME-independent).
#
# AIR-GAPPED CONTRACT (SPEC §6.5): the PATCH tier re-runs THIS script OFFLINE.
#   - This FIRST build (in CI, online) populates the cargo registry under $CARGO_HOME.
#   - The PATCH re-run resolves crates from that cache. The rlenv runtime exports
#     CARGO_NET_OFFLINE=true for the re-run so cargo won't try to refresh the
#     crates.io index over the (absent) network — so do NOT hard-code `--offline`
#     here (it would break this first, online build).
#   - For a FULLY self-contained image (no runtime flag needed) instead vendor:
#       cargo vendor --versioned-dirs vendor   # commit vendor/ + a .cargo/config.toml
#     with [source.crates-io] replace-with = "vendored-sources".
set -euo pipefail

# clang rejects SOURCE_DATE_EPOCH='' — must be unset or a valid integer.
[ -n "${SOURCE_DATE_EPOCH:-}" ] || unset SOURCE_DATE_EPOCH

: "${MAYHEM_JOBS:=$(nproc)}"
# cargo-fuzz has no --jobs flag; cargo reads parallelism from CARGO_BUILD_JOBS.
export CARGO_BUILD_JOBS="$MAYHEM_JOBS"

cd "$SRC"

# Functional test suite first, with the project's NORMAL flags (no sanitizer, no fuzz cfg), so
# mayhem/test.sh only RUNS it. cargo reuses the same $CARGO_HOME cache as the fuzz build below.
cargo test --no-run -p bee-block --features std,serde,dto,rand
cargo test --no-run -p bee-ternary --features std,serde
# bee-protocol, bee-protocol-types and the node crates need `protoc` (libp2p-noise build script), which the
# image does not ship, so they cannot build here; the other workspace crates with tests do.
cargo test --no-run -p bee-pow
cargo test --no-run -p bee-runtime
cargo test --no-run -p bee-tangle --features rand

# Rust ASan fuzz build. cargo-fuzz sets the ASan flag itself, but we pin it explicitly. DWARF < 4
# (SPEC 6.2 item 10) comes through RUST_DEBUG_FLAGS.
: "${RUST_DEBUG_FLAGS:=-C debuginfo=2 -C force-frame-pointers=yes -Z dwarf-version=3}"
# rustc ignores the clang $SANITIZER_FLAGS, but an explicitly EMPTY value (the no-sanitizer off-switch,
# SPEC 6.3) is honoured: no ASan then.
ASAN_RUSTFLAG="-Zsanitizer=address"
[ "${SANITIZER_FLAGS-x}" != "" ] || ASAN_RUSTFLAG=""
# Two tiny objects are linked BEFORE everything else (-Zpre-link-arg): dwarf3_first.c makes the first
# compile unit DWARF 3 (rustc's bundled ASan runtime is DWARF 5 and would otherwise come first), and
# lsan_off.cc turns leak detection off. C deps of libfuzzer-sys (cc crate) are built with -gdwarf-3.
OBJ_DIR="$SRC/mayhem/fuzz/target/mayhem-objs"
mkdir -p "$OBJ_DIR"
clang -c -g -gdwarf-3 mayhem/dwarf3_first.c -o "$OBJ_DIR/dwarf3_first.o"
clang++ -c -g -gdwarf-3 mayhem/lsan_off.cc -o "$OBJ_DIR/lsan_off.o"
export CFLAGS="${CFLAGS:-} -gdwarf-3" CXXFLAGS="${CXXFLAGS:-} -gdwarf-3"
export RUSTFLAGS="${RUSTFLAGS:-} --cfg fuzzing $ASAN_RUSTFLAG $RUST_DEBUG_FLAGS -Zpre-link-arg=$OBJ_DIR/dwarf3_first.o -Zpre-link-arg=$OBJ_DIR/lsan_off.o"

# Additive cargo-fuzz crate (upstream's bee-block/fuzz plus DTO and ternary targets). Its Cargo.lock is
# upstream's workspace lock, so crate versions are the ones upstream pinned.
FUZZ_DIR="mayhem/fuzz"
TRIPLE="x86_64-unknown-linux-gnu"

# Discover every target from the crate's fuzz_targets/ dir (one binary per target).
FUZZ_TARGETS=()
for f in "$FUZZ_DIR"/fuzz_targets/*.rs; do
  FUZZ_TARGETS+=("$(basename "${f%.*}")")
done
[ "${#FUZZ_TARGETS[@]}" -gt 0 ] || { echo "ERROR: no fuzz targets under $FUZZ_DIR/fuzz_targets/" >&2; exit 1; }

echo "=== cargo fuzz build (image nightly, ASan via RUSTFLAGS) ==="
echo "RUSTFLAGS=$RUSTFLAGS"
echo "targets: ${FUZZ_TARGETS[*]}"

# Use the image's DEFAULT toolchain (the Dockerfile pinned it). A `+toolchain`
# override would make rustup try to install another channel into the locked /opt/rust.
for t in "${FUZZ_TARGETS[@]}"; do
  echo "--- building fuzz target: $t ---"
  cargo fuzz build --fuzz-dir "$FUZZ_DIR" -O --debug-assertions "$t"
  bin="$SRC/$FUZZ_DIR/target/$TRIPLE/release/$t"
  [ -x "$bin" ] || { echo "ERROR: expected fuzz binary not found at $bin" >&2; exit 1; }
  cp "$bin" "/mayhem/$t"
  echo "built /mayhem/$t"
done

echo "build.sh complete"
