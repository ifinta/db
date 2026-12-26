# zsozso-db

A **shared Rust library** providing the decentralized database abstraction layer for the [Iceberg Protocol](https://zsozso.info) ecosystem. Consumed as a Cargo git dependency by all Iceberg Protocol apps.

The architecture and critical logic of this project are the results of human-led AI-assisted engineering. This unique workflow ensures industrial-grade reliability and accelerated deployment.

## Purpose

Provides the `Db`, `Sea`, and `NetworkGraph` traits and their GUN.js implementations for decentralized data storage and the MLM hierarchy.

## Core Traits

| Trait | Implementation | Purpose |
|-------|----------------|---------|
| `Db` | `GunDb` | Abstract GUN database interface (get/put/on/off) |
| `Sea` | `GunSea` | GUN SEA crypto operations (sign/verify/encrypt/decrypt) |
| `NetworkGraph` | `GunNetworkGraph` | MLM hierarchy: parent/worker/nickname/ancestry |
| `DbI18n` | Per-language structs | Error message localization |

## Module Layout

- `src/gundb/mod.rs` — `Db` trait, `GunValue` enum, `GunConfig` struct
- `src/gundb/gundb.rs` — `GunDb` implementation via `window.__gun_bridge`
- `src/gundb/sea.rs` — `GunSea` implementing `Sea` trait via `window.__sea_bridge`
- `src/network.rs` — `NetworkGraph` trait + `GunNetworkGraph` implementation
- `src/gundb/i18n/` — `DbI18n` implementations (English, Hungarian, French, German, Spanish)

## JS Bridges (`js/` Subtree)

Canonical GUN/SEA scripts and bridge wrappers are attached at `js/` via `git subtree` from [`js-gundb`](https://github.com/ifinta/js-gundb) (and staged flat into `dist/` by consuming apps):

| Bridge | JS file | Rust module |
|--------|---------|-------------|
| `__gun_bridge` | `js/gun_bridge.js` (+ `js/gun.js`) | `db::gundb` |
| `__sea_bridge` | `js/sea_bridge.js` (+ `js/sea.js`) | `db::gundb::sea` |

## Ecosystem

Sibling libraries: [ledger](https://github.com/ifinta/ledger), [store](https://github.com/ifinta/store), [zsozso-common](https://github.com/ifinta/zsozso-common), [js-gundb](https://github.com/ifinta/js-gundb)
