# keccak-selector

Local Keccak-256 selector calculator. No RPC, no wallet, no network.

## Quick start

```sh
cargo run --quiet -- transfer(address,uint256)
```

Output:

```text
0xa9059cbb	transfer(address,uint256)
```

Pass several signatures at once:

```sh
cargo run --quiet -- transfer(address,uint256) balanceOf(address) approve(address,uint256)
```

## Flags

| Flag | Meaning |
| --- | --- |
| `-h`, `--help` | Print usage and exit 0 |
| `-V`, `--version` | Print package name and version, exit 0 |

Exit codes:

| Code | Meaning |
| --- | --- |
| 0 | One or more selectors printed |
| 2 | No signatures, or an unknown flag |

Exit code 2 covers usage errors; no selector is printed in that case.

## Input rules

- Signatures are hashed exactly as passed, including spaces.
- The first four bytes of Keccak-256 become the selector.
- Output is `0x` plus eight lowercase hex characters, then a tab, then the input.
- Multiple signatures print in argument order.

## Examples

```sh
$ cargo run --quiet -- 'transfer(address,uint256)'
0xa9059cbb	transfer(address,uint256)

$ cargo run --quiet -- --version
keccak-selector 0.1.0
```

## Tests

```sh
cargo test
```

Test vectors cover ERC-20 selectors, the empty Keccak-256 digest, and first-four-byte extraction.
