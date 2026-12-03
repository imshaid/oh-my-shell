#!/bin/sh
# Makes the captures of the site: `site/capture/run.sh sample` runs scenes/sample.sh in a fresh
# container (no network, a new home) and writes site/captures/sample.ansi.
# The image comes from `site/capture/build.sh`.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)
image=${OMSH_CAPTURE_IMAGE:-omsh-site-capture:$version}
for scene in "$@"; do
  out=$(mktemp -d "${TMPDIR:-/tmp}/omsh-capture.XXXXXX")
  docker run --rm --network none -v "$here:/capture:ro" -v "$out:/out" "$image" \
    bash -c ". /capture/lib.sh && . /capture/scenes/$scene.sh"
  python3 -I "$here/tmux2cap.py" "$scene" "$out" > "$root/site/captures/$scene.ansi"
  rm -rf "$out"
  echo "wrote site/captures/$scene.ansi"
done
