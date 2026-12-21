#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
docker build -f tools/network-compose/Dockerfile -t openburseg-isolated:local .
cd tools/network-compose
compose() { docker compose -p "openburseg-qualify-$$" "$@"; }
trap 'compose down -v' EXIT
compose up -d
compose wait creator first second || true
compose logs
for role in creator first second; do
    test "$(docker inspect -f '{{.State.ExitCode}}' "$(compose ps -aq "$role")")" = 0
    compose logs "$role" | grep -q "verified isolated WSS role=$role bot=false"
done
for role in creator first; do
    compose logs "$role" | grep -q "verified isolated WSS role=$role bot=true"
done
