# Copilot Instructions — db (shared library)

## Overview

This is a **shared Rust library** (Cargo git dependency) providing the decentralized database abstraction layer for the Iceberg Protocol ecosystem. It is consumed as a Cargo git dependency by every Iceberg Protocol app (cyf, proof-of-zsozso, mlm, gun-connect, admin, merlin).

**This is NOT a standalone app.** It is a library crate — no `main.rs`, no `Dioxus.toml`, no PWA assets.

## Purpose

Provides the `Db` and `Sea` traits and their GUN.js implementations (`GunDb`, `GunSea`) for decentralized data storage, plus the `NetworkGraph` trait for the Iceberg Protocol MLM hierarchy.

## Module Layout

- **`src/db/mod.rs`** — `Db` trait (abstract GUN interface), `GunValue` enum, `GunConfig` struct
- **`src/db/network.rs`** — `NetworkGraph` trait: parent/worker/nickname/ancestry management for the MLM hierarchy (6-level depth). Implemented by `GunNetworkGraph`
- **`src/db/gundb/mod.rs`** — `GunDb` struct implementing `Db` trait via `window.__gun_bridge`
- **`src/db/gundb/gundb.rs`** — Full GUN bridge integration: async get/put/on/off, putSigned, poll_subscription
- **`src/db/gundb/sea.rs`** — `GunSea` struct implementing `Sea` trait: pair, pair_from_seed, sign, verify, encrypt, decrypt, work, secret
- **`src/db/gundb/i18n/`** — `DbI18n` trait + 5 language implementations (English, Hungarian, French, German, Spanish)

Note: The `Language` enum and `DbI18n` trait definition live in the `zsozso-common` crate. This library implements `DbI18n` for each language.

## Core Traits

| Trait | File | Implementation | Purpose |
|-------|------|----------------|---------|
| `Db` | `src/db/mod.rs` | `GunDb` | Abstract GUN database interface |
| `Sea` | `src/db/gundb/sea.rs` | `GunSea` | GUN SEA crypto operations |
| `NetworkGraph` | `src/db/network.rs` | `GunNetworkGraph` | Iceberg Protocol MLM hierarchy |
| `DbI18n` | `src/db/gundb/i18n/mod.rs` | Per-language structs | Error message localization |

## JS Bridges

This library depends on two JS bridge files (provided by the consuming app, not this library):

| Bridge | JS file | Rust module |
|--------|---------|-------------|
| `__gun_bridge` | `gun_bridge.js` | `db::gundb` |
| `__sea_bridge` | `sea_bridge.js` | `db::gundb::sea` |

External JS libraries: `gun.js`, `sea.js`

## Key Conventions

- All trait async methods use `#[allow(async_fn_in_trait)]`
- Errors are `Result<T, String>` — no custom error types
- I18n: each language has its own implementation file in `i18n/`; factory function `db_i18n(lang: Language)` selects implementation
- WASM ↔ JS communication via `window.__*_bridge` objects using `js_sys` and `wasm_bindgen`
- SEA-authenticated writes use `putSigned` for data integrity

## Ecosystem

Part of the [Iceberg Protocol](https://zsozso.info) — a decentralized hierarchical MLM infrastructure on the Stellar blockchain.

Sibling shared libraries: `ledger`, `store`
