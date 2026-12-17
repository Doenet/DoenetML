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
  wget \
  gnupg \
  ca-certificates \
  unzip

mkdir -p /etc/apt/keyrings

wget -qO- https://dl.google.com/linux/linux_signing_key.pub \
  | gpg --dearmor -o /etc/apt/keyrings/google-chrome.gpg

echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/google-chrome.gpg] https://dl.google.com/linux/chrome/deb/ stable main" \
  > /etc/apt/sources.list.d/google-chrome.list

apt_install google-chrome-stable

# Reduce image size by removing apt metadata
rm -rf /var/lib/apt/lists/*

google-chrome --version

# Install a ChromeDriver matching this Chrome into the image, and point
# webdriverio at it with CHROMEDRIVER_PATH (set in devcontainer-feature.json).
#
# Without it, webdriverio's `remote()` downloads a ChromeDriver at test time
# in every fresh container, and none of those requests has a timeout. On CI
# the container is fresh on every run, so that download sat inside the 40 s
# `beforeAll` of `doenetml-to-pretext`'s `pretext-export.test.ts`, which
# timed out in 11 of the 12 failures of the devcontainer jobs in 100 CI runs
# (Dec 2026). Downloading here moves that network step into the image build,
# which `.github/scripts/devcontainer-up-with-retry.sh` already retries.
#
# The exact Chrome version is tried first. Chrome for Testing normally
# publishes a ChromeDriver for every stable release; if it has not, fall back
# to the newest ChromeDriver of the same build (major.minor.build), which is
# what ChromeDriver's own version matching accepts.
chrome_version="$(google-chrome --version | grep -oE '[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+')"
chrome_build="${chrome_version%.*}"
cft_base="https://storage.googleapis.com/chrome-for-testing-public"
download_dir="$(mktemp -d)"

download_chromedriver() {
  wget --tries=3 --timeout=30 -q -O "${download_dir}/chromedriver.zip" \
    "${cft_base}/$1/linux64/chromedriver-linux64.zip"
}

if ! download_chromedriver "${chrome_version}"; then
  driver_version="$(wget --tries=3 --timeout=30 -qO- \
    "https://googlechromelabs.github.io/chrome-for-testing/LATEST_RELEASE_${chrome_build}")"
  echo "No ChromeDriver ${chrome_version}; using ${driver_version} for build ${chrome_build}"
  download_chromedriver "${driver_version}"
fi

unzip -q "${download_dir}/chromedriver.zip" -d "${download_dir}"
install -m 0755 "${download_dir}/chromedriver-linux64/chromedriver" /usr/local/bin/chromedriver
rm -r "${download_dir}"

chromedriver --version

# Keep Chrome at the version this ChromeDriver was matched to. webdriverio uses
# CHROMEDRIVER_PATH as-is, with no version check, so an `apt-get upgrade` in a
# long-lived container that moved Chrome to a new major version would make
# every WebDriver session fail with "session not created". The Chrome here is
# a headless test browser; to update it, rebuild the container, which installs
# a matching ChromeDriver again.
apt-mark hold google-chrome-stable
