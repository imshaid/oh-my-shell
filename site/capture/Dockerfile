# The image the site's terminal captures are made in. Debian 12, tmux for the terminal, git for the
# `~/demo` fixture, and one ordinary user. The shell is installed with the install command of
# README.md, unchanged, so the captures show the published release and the build exercises the
# install path. The version is passed in so that a stale image cannot be mistaken for the release.
FROM debian:12
ARG OMSH_VERSION
RUN apt-get update \
 && apt-get install -y --no-install-recommends tmux curl ca-certificates git \
 && rm -rf /var/lib/apt/lists/*
RUN useradd -m -u 1000 -s /bin/sh user
USER user
ENV HOME=/home/user LANG=C.UTF-8 PATH=/home/user/.local/bin:/usr/local/bin:/usr/bin:/bin
WORKDIR /home/user
RUN curl --proto '=https' --tlsv1.2 -fsSL \
  https://github.com/imshaid/oh-my-shell/releases/latest/download/install.sh | sh
RUN test "$(oh-my-shell --version)" = "oh-my-shell ${OMSH_VERSION}"
