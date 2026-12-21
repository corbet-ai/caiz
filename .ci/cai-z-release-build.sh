#!/usr/bin/env bash
# The package file of the caiz library, made by the release run (`cidr release build`):
#   caiz-<version>.crate as `cargo package` writes it, left in CIDR_RELEASE_DIR.
set -euo pipefail

: "${CIDR_RELEASE_DIR:?run by cidr release build}"
: "${CIDR_RELEASE_VERSION:?run by cidr release build}"

if [ -n "${CIDR_RELEASE_PROGRAM:-}" ] && [ "$CIDR_RELEASE_PROGRAM" != "caiz" ]; then
  echo "CIDR_RELEASE_PROGRAM=$CIDR_RELEASE_PROGRAM is not caiz" >&2
  exit 1
fi

mkdir -p "$CIDR_RELEASE_DIR"
out_dir=$(cd "$CIDR_RELEASE_DIR" && pwd -P)

root=$(git rev-parse --show-toplevel)
work=$(mktemp -d)
trap 'chmod -R u+w "$work" 2>/dev/null || true; rm -r "$work"' EXIT

git -C "$root" archive HEAD | tar -x -C "$work"

grep -qxF "version = \"$CIDR_RELEASE_VERSION\"" "$work/Cargo.toml" || {
  echo "Cargo.toml does not say version $CIDR_RELEASE_VERSION" >&2
  exit 1
}

export CARGO_TARGET_DIR="$work/target"
# No compiler wrapper of the job's environment may touch the release's bytes.
export RUSTC_WRAPPER='' RUSTC_WORKSPACE_WRAPPER='' CARGO_BUILD_RUSTC_WRAPPER='' CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER=''
# `cargo package` builds what it packed, so a file the crate lacks fails here.
(cd "$work" && cargo package --locked)

install -m 0644 "$CARGO_TARGET_DIR/package/caiz-$CIDR_RELEASE_VERSION.crate" \
  "$out_dir/caiz-$CIDR_RELEASE_VERSION.crate"
