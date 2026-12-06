#!/usr/bin/env bash
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
#
# publish-dev-kit.sh — build the sidekicks-dev kit (sbx/kits/sidekicks-dev) for linux/amd64 and
# linux/arm64 and push it to Docker Hub (issue #116). Modelled on mini-me-kit's
# 04-publish-rust-toolchain-kit.sh.
#
#   docker login                          once, with the Docker Hub account
#   scripts/publish-dev-kit.sh            pushes docker.io/k33g/sidekicks-dev-kit:0.1.1 and :latest
#   TAG=0.1.2 scripts/publish-dev-kit.sh  another version (keep it equal to `version:` in the yaml)
#   DOCKER_HUB_NAMESPACE=foo …            another namespace
#   SIGN=1 …                              sign the kit after the push (`sbx kit sign`)

set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
namespace="${DOCKER_HUB_NAMESPACE:-k33g}"
tag="${TAG:-0.1.1}"
kit_dir="${root}/sbx/kits/sidekicks-dev"
image="docker.io/${namespace}/sidekicks-dev-kit"
builder="sandbox-kit-builder"

if ! docker buildx inspect "${builder}" >/dev/null 2>&1; then
  docker buildx create --name "${builder}" --driver docker-container >/dev/null
fi

# The descriptor is passed as the "Dockerfile": its `# syntax=docker/sandbox-kit:3` line selects
# the kit frontend, which builds the overlay from sidekicks-dev.dockerfile.
docker buildx build "${kit_dir}" -f "${kit_dir}/sidekicks-dev.yaml" \
  --builder "${builder}" \
  --platform linux/amd64,linux/arm64 \
  -t "${image}:${tag}" \
  -t "${image}:latest" \
  --push

if [ "${SIGN:-0}" = "1" ]; then
  sbx kit sign "${image}:${tag}"
fi
echo "published ${image}:${tag}"
