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
#
# It also makes apt retry a download that fails. snapshot.ubuntu.com can
# answer 500 or 502 for a few minutes (it did for gnupg2's debs on 17 Dec
# 2026, failing every image build for longer than the build's own retries
# lasted). apt waits longer between each retry, up to 30 seconds, so eight
# of them ride out about two and a half minutes for each file. The setting
# stays in the container too.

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

retries=/etc/apt/apt.conf.d/80-retries
echo 'Acquire::Retries "8";' >"${retries}"
echo "apt-snapshot: a failed download is retried 8 times (${retries})"

sed -i '/^Snapshot:/d' "${sources}"
sed -i "/^Types:/a Snapshot: ${date}" "${sources}"
echo "apt-snapshot: the Ubuntu archives are pinned to ${date}"
