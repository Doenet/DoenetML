#!/usr/bin/env bash
#
# Print the tag of the prebuilt devcontainer image for the current checkout:
# `sha-` and a hash of every file under `.devcontainer/`. The image workflow
# (`.github/workflows/devcontainer-image.yml`) pushes the image under this tag,
# and the CI jobs that run in the devcontainer pull it
# (`devcontainer-up-prebuilt.sh`). A change to `.devcontainer/` changes the
# tag, so a pull request that changes the container builds its own instead of
# pulling an image made from the old one.
#
# Usage: bash .github/scripts/devcontainer-image-tag.sh   (from the repo root)

set -euo pipefail

hash=$(
    find .devcontainer -type f -print0 |
        LC_ALL=C sort -z |
        xargs -0 sha256sum |
        sha256sum |
        cut -c1-16
)
echo "sha-${hash}"
