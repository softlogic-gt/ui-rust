# PHP 8.3 CLI. The cases use the SQLite it ships with (pdo_sqlite), so they need no network.
FROM php:8.3-cli

RUN apt-get update \
    && apt-get install --no-install-recommends --yes git unzip \
    && rm -rf /var/lib/apt/lists/*

COPY --from=composer:2 /usr/bin/composer /usr/bin/composer
