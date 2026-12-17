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

# For a longer one, `apt-install PACKAGE...` (what this repository's features
# call) updates and installs from the snapshot, and if that still fails,
# installs once from the live archives and puts the pin back. A build that
# falls back says so; the live archives are what the build used before the
# pin, so it is no worse than that.
cat >/usr/local/sbin/apt-install <<'SCRIPT'
#!/usr/bin/env bash
# apt-install PACKAGE...: apt-get update, then install the packages without
# recommends, from the snapshot the apt-snapshot feature pins; if that fails,
# once more from the live archives, with the pin put back afterwards.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
sources="${APT_INSTALL_SOURCES:-/etc/apt/sources.list.d/ubuntu.sources}"
attempt() { apt-get update && apt-get install -y --no-install-recommends "$@"; }
if attempt "$@"; then
    exit 0
fi
if ! grep -q '^Snapshot:' "${sources}" 2>/dev/null; then
    exit 1
fi
echo "apt-install: the snapshot failed; installing from the live archives" >&2
cp "${sources}" "${sources}.pinned"
sed -i '/^Snapshot:/d' "${sources}"
status=0
attempt "$@" || status=$?
mv "${sources}.pinned" "${sources}"
exit "${status}"
SCRIPT
chmod 755 /usr/local/sbin/apt-install
