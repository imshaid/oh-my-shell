#!/bin/sh
# Runs the published installer (and the .deb where there is apt) in fresh containers, one for each
# image, and prints one block of lines for each. Run by hand; it needs docker and a network, and it
# downloads the real release. Usage: site/tools/install-matrix.sh REPO_URL VERSION [IMAGE...]
#
# Debian 11 is left out: its package archive no longer serves curl, so nothing can be tested there.
# Nothing here touches the host: every container is removed when it ends.
set -u
repo=${1:?usage: install-matrix.sh REPO_URL VERSION [IMAGE...]}
version=${2:?usage: install-matrix.sh REPO_URL VERSION [IMAGE...]}
shift 2
images=${*:-debian:12 debian:13 ubuntu:22.04 ubuntu:24.04 fedora:latest archlinux:latest ubuntu:20.04 alpine:latest}

inner='
set -u
echo "IMAGE $(. /etc/os-release; echo "$PRETTY_NAME")"
echo "CPU $(uname -m)"
if command -v apt-get >/dev/null; then apt-get update -qq >/dev/null 2>&1; apt-get install -y -qq curl ca-certificates >/dev/null 2>&1
elif command -v dnf >/dev/null; then dnf install -y -q curl >/dev/null 2>&1
elif command -v pacman >/dev/null; then pacman -Sy --noconfirm curl >/dev/null 2>&1
elif command -v apk >/dev/null; then apk add --quiet curl >/dev/null 2>&1; fi
echo "GLIBC $(getconf GNU_LIBC_VERSION 2>&1)"
curl -fsSLo /tmp/install.sh "$REPO/releases/download/v$VERSION/install.sh"
echo "CURL_STATUS $?"
out=$(sh /tmp/install.sh --version "$VERSION" 2>&1)
echo "INSTALL_STATUS $?"
printf "%s\n" "$out" | tail -n 4 | sed "s/^/INSTALL_OUT /"
export PATH="$HOME/.local/bin:$PATH"
echo "VERSION $(oh-my-shell --version 2>&1)"
echo "DASH_C $(oh-my-shell -c "echo hi" 2>&1)"
echo "OMSH_STATUS $(omsh status 2>&1 | head -n 1)"
if command -v apt-get >/dev/null; then
  arch=$(dpkg --print-architecture)
  curl -fsSLo /tmp/omsh.deb "$REPO/releases/download/v$VERSION/oh-my-shell_${VERSION}-1_${arch}.deb"
  apt-get install -y -qq /tmp/omsh.deb >/dev/null 2>&1
  echo "DEB_STATUS $?"
  echo "DEB_VERSION $(/usr/bin/oh-my-shell --version 2>&1)"
  echo "DEB_SHELLS $(grep -c oh-my-shell /etc/shells)"
fi
'
for image in $images; do
    echo "=== $image"
    docker run --rm --network host -e REPO="$repo" -e VERSION="$version" "$image" sh -c "$inner" 2>&1
done
