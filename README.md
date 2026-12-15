# csgt-auth

Login, registration, password reset, email verification and password confirmation screens for CSGT apps.

Port of [`csgt/ui`](https://github.com/csgt/ui) `v4.1000.27` to [Laravel for Rust](https://laravel.com/rust). It works on its own and composes with the other `csgt-*` packages.

## Installation

```toml
[dependencies]
csgt-auth = { git = "https://github.com/softlogic-gt/ui-rust", tag = "v0.3.0" }
```

## Usage

The application registers `AuthServiceProvider::<User>` and calls `csgt_auth::pages` in `with_auth`: see [docs/usage.md](docs/usage.md) and [docs/](docs/README.md). Coming from the PHP package? [docs/parity.md](docs/parity.md) maps every PHP feature to its Rust counterpart.

## Development

See [AGENTS.md](AGENTS.md). It is written for coding agents and is the shortest complete guide for people too.
