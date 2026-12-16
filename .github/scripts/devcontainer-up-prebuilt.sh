#!/usr/bin/env bash
#
# Start the devcontainer from the prebuilt image when there is one, else build
# it as before.
#
# Building the image runs `apt-get install` in several features, and the Ubuntu
# security mirror sometimes publishes its package index before all of its
# servers have the files: a fresh `apt-get update` lists a version that the
# download then gets `404 Not Found` for, and the build fails at random. The
# image workflow (`.github/workflows/devcontainer-image.yml`) builds the image
# from `.devcontainer/` and pushes it to a private ghcr.io package linked to
# this repository, tagged by a hash of `.devcontainer/`
# (`devcontainer-image-tag.sh`), so a CI job whose `.devcontainer/` is
# unchanged pulls it and runs no apt at all.
#
# The image carries the devcontainer.json settings in its metadata label
# (`postCreateCommand`, `containerEnv`, `remoteEnv`), so starting from it with
# a config that names only the image gives the same container as a build.
#
# The package is private: the job logs in with its GITHUB_TOKEN
# (`GHCR_TOKEN`, `GHCR_USER`), which can read it when the job has
# `packages: read`. A pull request from a fork has a token that can't, so its
# pull fails. When the pull fails (that, a pull request that changes
# `.devcontainer/`, so its tag was never pushed, or ghcr unreachable), this
# falls back to building, through `devcontainer-up-with-retry.sh`.
#
# Usage:
#   bash .github/scripts/devcontainer-up-prebuilt.sh --workspace-folder .
#
# All arguments are forwarded to `devcontainer up`.

set -euo pipefail

# The image to pull; DEVCONTAINER_IMAGE overrides it (a local registry, to test).
image="${DEVCONTAINER_IMAGE:-ghcr.io/doenet/doenetml-devcontainer}"
tag=$(bash "$(dirname "$0")/devcontainer-image-tag.sh")

if [ -n "${GHCR_TOKEN:-}" ]; then
    echo "${GHCR_TOKEN}" |
        docker login ghcr.io -u "${GHCR_USER:-github-actions}" --password-stdin ||
        echo "=== could not log in to ghcr.io ==="
fi

if docker pull "${image}:${tag}"; then
    echo "=== using the prebuilt devcontainer image ${image}:${tag} ==="
    override="${RUNNER_TEMP:-/tmp}/devcontainer-prebuilt.json"
    printf '{ "image": "%s:%s" }\n' "${image}" "${tag}" >"${override}"
    devcontainer up --override-config "${override}" "$@"
else
    echo "=== no prebuilt devcontainer image ${image}:${tag}; building it ==="
    bash "$(dirname "$0")/devcontainer-up-with-retry.sh" "$@"
fi
