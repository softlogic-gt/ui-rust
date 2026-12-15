#!/usr/bin/env sh
# Regenerates parity/fixtures from the PHP package, inside Docker.
# Composer needs the network, so it runs first. The cases run with `--network none`: they use SQLite.
# Usage: parity/run.sh [case ...]
set -eu

dir=$(cd "$(dirname "$0")" && pwd)

docker build --quiet --tag csgt-auth-parity "$dir" >/dev/null

docker run --rm \
    --user "$(id -u):$(id -g)" \
    --env COMPOSER_HOME=/tmp/composer \
    --volume "$dir":/parity \
    --workdir /parity \
    csgt-auth-parity \
    composer install --quiet --no-interaction --no-progress ${PARITY_COMPOSER_FLAGS:-}

docker run --rm \
    --network none \
    --user "$(id -u):$(id -g)" \
    --volume "$dir":/parity \
    --workdir /parity \
    csgt-auth-parity \
    php generate.php "$@"
