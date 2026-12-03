#!/bin/sh
# Makes the captures of the site: `site/capture/run.sh sample` runs scenes/sample.sh in a fresh
# container (no network, a new home) and writes site/captures/NAME.ansi for every `snap NAME` of
# the scene. A scene whose first line is `# net: host` runs with the host's network instead (only
# the scene that shows the installer does, because it downloads the release).
# The image comes from `site/capture/build.sh`.
set -eu
failed=""
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)
image=${OMSH_CAPTURE_IMAGE:-omsh-site-capture:$version}
for scene in "$@"; do
  net=none
  if [ "$(head -n 1 "$here/scenes/$scene.sh")" = "# net: host" ]; then net=host; fi
  out=$(mktemp -d "${TMPDIR:-/tmp}/omsh-capture.XXXXXX")
  if ! docker run --rm --network "$net" -v "$here:/capture:ro" -v "$out:/out" "$image" \
    bash -c ". /capture/lib.sh && . /capture/scenes/$scene.sh"; then
    echo "FAILED: $scene" >&2; failed="$failed $scene"; rm -rf "$out"; continue
  fi
  for txt in "$out"/*.txt; do
    name=$(basename "$txt" .txt)
    python3 -I "$here/tmux2cap.py" "$name" "$out" > "$root/site/captures/$name.ansi"
    echo "wrote site/captures/$name.ansi"
  done
  rm -rf "$out"
done
if [ -n "$failed" ]; then echo "scenes that failed:$failed" >&2; exit 1; fi
