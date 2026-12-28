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

## The zones of ckg and cot

One mapping, `zone_of_ckg` and `zone_of_cot` (`caiz map --from ckg|cot <word>`). A job
starts only on a zone: a missing or unknown word is refused, never guessed.

| `ckg` | `cot` | zone |
| --- | --- | --- |
| `public` (public repository content) | `public` | `public` |
| `agents-trusted` | `internal` | `private` |
| `private-owner`, `restricted` | `personal` | `confidential` |
| `never-index`, `personal` | `secret` | none: no job carries it |

`personal` means different things on the two sides, so the caller says whose word it is.
The tests hold every word of `ckg` in the table, written out by hand (`ckgz` is not public), and
every sensitivity of `cot`'s journal at a pinned commit; moving that pin past a new sensitivity
fails the build until it has a row here. A new word of `ckg`, or one that only a policy file
defines, does not fail the build: it is refused as unknown.

## Commands

The `caiz` binary loads a directory of zone declarations (`--zones DIR`, default `zones`) and
prints or validates them. It is read-only: it never matches orders, reserves slots, observes
quotas, or writes state.

| command | flags | output | exit |
| --- | --- | --- | --- |
| `caiz map --from ckg\|cot <word>` | `--from` (required) | the zone on stdout, or the refusal on stderr | `0` with a zone, `1` where no job may start |
| `caiz check` | `--json` | one `zone <id>: ...` line per error on stderr; `--json` prints `{"zones": <count>, "errors": [...]}` on stdout | `0` when every declaration is valid, `1` otherwise |
| `caiz list` | `--json` | `id label why` rows sorted by zone (`public`, `private`, `confidential`) after a header; `--json` prints an array of `{id, label, why}` | `0`, or `1` on error |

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
releases declare `.ci/release.toml` and build
`caiz-<version>.crate` with `cargo package`; releases are cut by dispatching the
`release` workflow on `main`.

## Licence

LGPL-3.0-only WITH LGPL-3.0-linking-exception. See `LICENSE` and
`LICENSES/`.
