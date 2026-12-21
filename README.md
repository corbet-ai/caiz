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

## Build and checks

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```
