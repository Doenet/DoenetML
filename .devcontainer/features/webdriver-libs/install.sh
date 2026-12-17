#!/usr/bin/env bash
set -euo pipefail

export DEBIAN_FRONTEND=noninteractive

# The apt-snapshot feature's `apt-install`, which retries and falls back to
# the live archives when the snapshot mirror is down; plain apt without it.
apt_install() {
    if [ -x /usr/local/sbin/apt-install ]; then
        /usr/local/sbin/apt-install "$@"
    else
        apt-get update && apt-get install -y --no-install-recommends "$@"
    fi
}

apt_install \
    libglib2.0-0 \
    libnss3 \
    libnspr4 \
    libatk1.0-0 \
    libatk-bridge2.0-0 \
    libcups2 \
    libdrm2 \
    libxkbcommon0 \
    libxcomposite1 \
    libxdamage1 \
    libxfixes3 \
    libxrandr2 \
    libgbm1 \
    libpango-1.0-0 \
    libcairo2 \
    libasound2t64 \
    libx11-6 \
    libx11-xcb1 \
    libxcb1 \
    libxext6 \
    libxrender1 \
    libxshmfence1 \
    ca-certificates \
    fonts-liberation \
    libgtk-3-0 \
    xvfb \
    vim

rm -rf /var/lib/apt/lists/*
