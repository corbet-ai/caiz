#!/usr/bin/env bash
# The source archive of a caiz library release, made by the release run (`cidr release build`):
#   caiz-v<version>.tar.gz, written deterministically into CIDR_RELEASE_DIR.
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
commit_ts=$(git -C "$root" log -1 --format=%ct HEAD)

work=$(mktemp -d)
trap 'chmod -R u+w "$work" 2>/dev/null || true; rm -r "$work"' EXIT

src_dir="$work/src"
target_dir="$work/target"
mkdir -p "$src_dir" "$target_dir"

git -C "$root" archive HEAD | tar -x -C "$src_dir"

grep -qxF "version = \"$CIDR_RELEASE_VERSION\"" "$src_dir/Cargo.toml" || {
  echo "Cargo.toml does not say version $CIDR_RELEASE_VERSION" >&2
  exit 1
}

(
  cd "$src_dir"
  export CARGO_TARGET_DIR="$target_dir"
  cargo build --locked --release
)

if [ -e "$src_dir/target" ]; then
  echo "archived tree unexpectedly contains target/" >&2
  exit 1
fi

out="$out_dir/caiz-v${CIDR_RELEASE_VERSION}.tar.gz"
LC_ALL=C tar --sort=name --mtime="@$commit_ts" --owner=0 --group=0 --numeric-owner -C "$src_dir" -cf - . | gzip -9 -n > "$out"

entries=$(tar -tzf "$out")
if printf '%s\n' "$entries" | grep -Eq '(^/|(^|/)\.\.(/|$)|^\./target(/|$)|^target(/|$)|/target(/|$))'; then
  echo "tarball contains forbidden path (absolute, .., or target/): $out" >&2
  exit 1
fi
if printf '%s\n' "$entries" | grep -Fq "$work"; then
  echo "tarball contains scratch build path: $out" >&2
  exit 1
fi

normalized=$(printf '%s\n' "$entries" | sed 's|^\./||')
for required in \
  Cargo.toml \
  src/lib.rs \
  src/map.rs \
  src/zone.rs \
  zones/public.toml \
  zones/private.toml \
  zones/confidential.toml; do
  if ! printf '%s\n' "$normalized" | grep -qxF "$required"; then
    echo "tarball missing required file: $required" >&2
    exit 1
  fi
done
