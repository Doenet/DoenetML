#!/usr/bin/env bash
#
# Pin the Ubuntu archives to one snapshot of snapshot.ubuntu.com.
#
# The live archives can publish a package index before all of their servers
# have the files it lists: a fresh `apt-get update` then names a version whose
# download gets `404 Not Found`, and the image build fails at random (it did
# for `python3.12 3.12.3-1ubuntu0.19` on security.ubuntu.com). A snapshot is
# frozen, so its index and its files always agree.
#
# This adds `Snapshot: <date>` to each stanza of the Ubuntu sources, so apt
# reads the Ubuntu archives as they were at that date. Other sources (Google's
# for chrome) are left live. It must install before every feature that runs
# apt (`overrideFeatureInstallOrder` in devcontainer.json). The pin stays in
# the container: `apt-get install` there installs from the same snapshot.
# Running it again with another date replaces the pin.
#
# The date is the feature's `date` option in devcontainer.json; the weekly
# workflow `devcontainer-apt-snapshot.yml` proposes a newer one.

set -euo pipefail

date="${DATE:-}"
if [ -z "${date}" ]; then
    echo "apt-snapshot: no date given; the Ubuntu archives stay live"
    exit 0
fi
if ! [[ "${date}" =~ ^[0-9]{8}T[0-9]{6}Z$ ]]; then
    echo "apt-snapshot: '${date}' is not a snapshot id like 20261210T000000Z" >&2
    exit 1
fi

sources=/etc/apt/sources.list.d/ubuntu.sources
if [ ! -f "${sources}" ]; then
    echo "apt-snapshot: ${sources} not found" >&2
    exit 1
fi

sed -i '/^Snapshot:/d' "${sources}"
sed -i "/^Types:/a Snapshot: ${date}" "${sources}"
echo "apt-snapshot: the Ubuntu archives are pinned to ${date}"

# snapshot.ubuntu.com has outages of a few minutes, answering `503 Service
# Unavailable` for every file (it failed CI's devcontainer jobs on
# 2026-12-17). apt retries each download, waiting twice as long each time up
# to 30 s, which rides out a short one, for every feature that runs apt.
cat >/etc/apt/apt.conf.d/80-retries <<'CONF'
Acquire::Retries "6";
Acquire::Retries::Delay::Maximum "30";
CONF

# For a longer outage, or a snapshot that answers but slowly (from the
# evening of 2026-12-17 it served packages at 50–800 kB/s, against 15 MB/s
# from Ubuntu's own mirror, and the devcontainer jobs ran out of their 25
# minutes), `apt-install PACKAGE...`, which this repository's features call,
# installs from the snapshot within a time budget and otherwise from the live
# archives. The budget is the index refresh's 3 minutes, then 60 s plus 2 s
# per MB to download (at least 500 kB/s); installing from the downloaded
# files is never cut short. Once the snapshot has failed, the rest of the
# build installs from the live archives (/var/lib/apt-install/live). The pin
# stays in the sources either way. The live archives are what the build used
# before the pin, so a fallback is no worse than that, and it says so.
mkdir -p /var/lib/apt-install
cat >/usr/local/sbin/apt-install <<'SCRIPT'
#!/usr/bin/env bash
# apt-install PACKAGE...: install the packages without recommends, from the
# snapshot the apt-snapshot feature pins, within a time budget for the index
# and the downloads; if that fails or runs out of time, from the live
# archives, with the pin put back afterwards.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
sources="${APT_INSTALL_SOURCES:-/etc/apt/sources.list.d/ubuntu.sources}"
live_marker="${APT_INSTALL_STATE:-/var/lib/apt-install}/live"
install_args=(-y --no-install-recommends)

from_snapshot() {
    timeout --kill-after=10 180 apt-get update || return 1
    local bytes
    bytes=$(apt-get install "${install_args[@]}" --print-uris -qq "$@" |
        awk '{ s += $3 } END { print s + 0 }') || return 1
    local budget=$((60 + bytes / 500000))
    echo "apt-install: $((bytes / 1000000)) MB to download from the snapshot, within ${budget} s"
    timeout --kill-after=10 "${budget}" apt-get install "${install_args[@]}" --download-only "$@" || return 1
    apt-get install "${install_args[@]}" "$@"
}

from_live() {
    cp "${sources}" "${sources}.pinned"
    sed -i '/^Snapshot:/d' "${sources}"
    local status=0
    { apt-get update && apt-get install "${install_args[@]}" "$@"; } || status=$?
    mv "${sources}.pinned" "${sources}"
    return "${status}"
}

if ! grep -q '^Snapshot:' "${sources}" 2>/dev/null; then
    apt-get update
    exec apt-get install "${install_args[@]}" "$@"
fi
if [ ! -e "${live_marker}" ]; then
    if from_snapshot "$@"; then
        exit 0
    fi
    echo "apt-install: the snapshot failed or was too slow; installing from the live archives, as the rest of this build will" >&2
    mkdir -p "$(dirname "${live_marker}")"
    touch "${live_marker}"
fi
from_live "$@"
SCRIPT
chmod 755 /usr/local/sbin/apt-install
