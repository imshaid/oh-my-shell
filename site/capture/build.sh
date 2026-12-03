#!/bin/sh
# Builds the capture image for the version in Cargo.toml. The build downloads the published
# release with the install command of README.md. `--network host` is used because the default
# bridge of some docker setups has no DNS; the captures themselves run with no network at all.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)
docker build --network host --build-arg "OMSH_VERSION=$version" -t "omsh-site-capture:$version" "$here"
