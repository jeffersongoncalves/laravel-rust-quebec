![Laravel Rust Quebec](banners/laravel-rust-quebec.png)

# Laravel Rust Quebec

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-quebec?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-quebec/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-quebec/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-quebec/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-quebec?style=flat-square)](LICENSE.md)

Quebec Law 25 (Act respecting the protection of personal information in the private sector) core for [Laravel for Rust](https://laravel.com/rust): personal and sensitive information (s. 2 and 12), information communicated outside Quebec (s. 17) and information collected with technology that identifies, locates or profiles the person (s. 8.1), typed on each column, on top of the [laravel-rust-privacy](https://github.com/jeffersongoncalves/laravel-rust-privacy) engine (inventory, export, anonymization, retention, audit log, consent ledger, k-anonymity).

Rust port of [jeffersongoncalves/laravel-quebec](https://github.com/jeffersongoncalves/laravel-quebec).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.
>
> This crate gives you tooling. It does not make you compliant on its own.

## Installation

```toml
[dependencies]
laravel-rust-quebec = { git = "https://github.com/jeffersongoncalves/laravel-rust-quebec" }
```

Register `QuebecServiceProvider` instead of `PrivacyServiceProvider`: it is the same provider (models, purposes, the `privacy_*` migrations and `privacy:*` commands), keyed with `QUEBEC_HASH_KEY`.

```rust
use laravel_rust_quebec::{DataCategory, Field, ModelSpec, QuebecField, QuebecServiceProvider, Strategy};

Application::configure()
    .with_providers(|providers| {
        providers.add(
            QuebecServiceProvider::new().model(
                ModelSpec::new("Customer", "customers")
                    .field(
                        Field::new("email")
                            .anonymize(Strategy::Hash)
                            .purpose("billing")
                            .outside_quebec(),              // privacy impact assessment first (s. 17)
                    )
                    .field(
                        Field::new("location")
                            .category(DataCategory::Sensitive)
                            .profiling(),                   // locating technology (s. 8.1)
                    ),
            ),
        );
    })
```

| Env | Default | |
|---|---|---|
| `QUEBEC_HASH_KEY` | `PRIVACY_HASH_KEY`, then `APP_KEY` | Key of the `Hash` strategy's HMAC-SHA256 |

## Usage

The category, purpose and `outside_quebec`/`profiling` flags land in the inventory (`privacy:inventory`); everything else is the engine's:

```rust
use laravel_rust_quebec::privacy;

privacy::inventory();                              // one row per column, with category/purpose/outside_quebec/profiling
privacy::export("Customer", 1_i64).await?;         // access (s. 27), structured and commonly used
privacy::anonymize("Customer", 1_i64).await?;      // destruction or anonymization (s. 23), tombstoned and audited
```

Categories: `Personal`, `Sensitive`. Inventory details are strings (`"true"` for `outside_quebec`/`profiling`).

Errors come back as `laravel::Result` (unknown model, missing record, no hash key, query errors).

Differences from the PHP package: columns are declared on a `ModelSpec` (no `#[PersonalData]` attribute or model trait), the anonymize strategies are the engine's `Strategy`, and the `Generalize` helpers and k-anonymity are `privacy::Quasi` / `privacy::k_anonymity`.

## Testing

```bash
cargo test
```

On Windows, run the database tests in Docker (`rust:1`); SQLite paths on `D:\` trip the test database.

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
