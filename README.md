# caiz

`caiz` is letter `z` of `corbet-ai`.

Zones are the compartments an order and an account declare: `public` is the
default and the only zone a free account may serve. Matching is fail-closed in
`cai-m` (an order's zone must be declared by the chosen account); this
repository owns the zone type and its data, never the matching.

## Zones

| id | label | who may serve it |
| --- | --- | --- |
| `public` | Public | Any account, including free/public accounts. |
| `private` | Private | Declared subscription/operator accounts (confined to declared accounts). |
| `confidential` | Confidential | Local hardware only; nothing leaves the machine. |

The live zone declarations on accounts are settings: they stay in the server
repository's `configs/`. This repository holds only code, the zone type, and the
shipped example declarations under `zones/`.

## Commands

The `caiz` binary loads a directory of zone declarations (`--zones DIR`, default `zones`) and
prints or validates them. It is read-only: it never matches orders, reserves slots, observes
quotas, or writes state.

| command | flags | output | exit |
| --- | --- | --- | --- |
| `caiz check` | `--json` | one `zone <id>: ...` line per error on stderr; `--json` prints `{"zones": <count>, "errors": [...]}` on stdout | `0` when every declaration is valid, `1` otherwise |
| `caiz list` | `--json` | `id  label  why` rows sorted by zone (`public`, `private`, `confidential`) after a header; `--json` prints an array of `{id, label, why}` | `0` |

Unknown flags are rejected by `clap` with exit `2`.

## Build and checks

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
caiz check --zones zones   # after cargo build
caiz list
```

## CI and release

The `.ci/ccid.toml` `verify` job runs `fmt`, `clippy`, and `test`. Library
releases declare `.ci/release.toml` and build a deterministic
`caiz-v<version>.tar.gz` source archive; the release worker cuts the tag after
`main` is pushed.
