#!/usr/bin/env bash
# Stage the PilotVector Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.pilotvector-nightly"
# The GUI goes into the hidden folder; `bin/pilotvector` below is the launcher that starts it.
mv "$stage/bin/pilotvector-bin" "$stage/bin/.pilotvector-nightly/pilotvector-bin"
cp "$here/nightly-launch.sh" "$stage/bin/pilotvector"
chmod 755 "$stage/bin/pilotvector"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
