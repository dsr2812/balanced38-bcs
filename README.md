# `bcs60`

[![CI](https://github.com/dsr2812/balanced38-bcs/actions/workflows/ci.yml/badge.svg)](https://github.com/dsr2812/balanced38-bcs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/bcs60.svg)](https://crates.io/crates/bcs60)
[![docs.rs](https://docs.rs/bcs60/badge.svg)](https://docs.rs/bcs60)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

Exact base-60 (sexagesimal) rationals with the honesty bit.

`BCS` is a canonical exact rational: a sign, a `u128` numerator and a positive
`u128` denominator, reduced. `Exactness` records whether the base-60 expansion
terminates:

- `ExactRegular` — the denominator's prime factors are only `2`, `3`, `5`;
  the base-60 expansion terminates.
- `ExactNonregular` — the rational is exact, but its base-60 expansion does
  not terminate.
- `Approx` — a bounded float window; not claimed exact.

## Example

```rust
use bcs60::{BCS, Exactness};

let third = BCS::from_ratio(1, 3);
assert_eq!(third.to_sexagesimal(4), "0;20");
assert_eq!(third.exactness(), Exactness::ExactRegular);

let seventh = BCS::from_ratio(1, 7);
assert_eq!(seventh.exactness(), Exactness::ExactNonregular);

let shift = BCS::from_ratio(60, 38);
assert_eq!(shift.exactness(), Exactness::ExactNonregular);
```

## The theorem pack

Four claims, proved on paper and checked in code:

1. **Termination** — a reduced `p/q` terminates in base 60 iff `q`'s prime
   factors are only `2`, `3`, `5`; the finite digits reconstruct the value.
2. **Field laws** — identity, commutativity, associativity, inverse and
   distributivity on exact values, under the no-overflow condition.
3. **Canonical form** — every exact value is reduced, has a positive
   denominator, a separate sign and the zero `0/1`.
4. **Flag law** — exactness combines by the weaker flag; `Approx` survives
   division.

The checks include a **65,536-row** corpus against Python `fractions`, a
**1,000-row** termination check, the field-law identities and the `Approx`
division case. The label for this crate's theorem pack is **PROVED** (paper
+ code + tests) and **not ESTABLISHED**. The full proofs and boundary are in
`THEOREMS.md`.

**Separate Lean research record (not part of this crate).** A separate Lean 4
record covers an exact-core model of `BCS`, the T1 regularity criterion, the
executable `is_regular` factor-strip model, one-way regular-denominator
fractional reconstruction, and a conservative bounded-`u128` precondition
model. A narrow Aeneas/Charon refinement proves the Rust `is_regular(u128)`
returns the model result for every Aeneas `u128`; its trust boundary is the
Aeneas/Charon translation plus hand-filled owned-array iterator externals,
and Charon/Aeneas regeneration is not rerun by the gate. These results are
**PROVEN (Lean model / bounded-scope refinement)** and **SUPPORTED**, **not
ESTABLISHED**. They do not change this crate's Rust API or implementation,
and no full BCS arithmetic, digits, `f64`/`Approx`, or exact overflow-guard
refinement is claimed.

## Limits

- Numerator and denominator are `u128`. Exact operations that overflow panic
  with `BCS overflow`; they do not wrap silently.
- `from_ratio(_, 0)` panics; `div_by_reciprocal` by zero panics.
- Non-regular values are exact; their digit window truncates at the requested
  number of places. `Approx` is a bounded window, not an exact claim.
- `from_scribe_value` is approximate; non-finite values return the zero
  `Approx` window.
- `PartialEq` includes `Exactness`. Two values with the same rational but
  different flags are not `==`; compare `neg()`, `numerator()` and
  `denominator()` for value equality.
- `no_std` with `alloc`; no normal dependencies. The `std` feature is used by
  the tests.

## What this is not

- Not `wide_b38` (arbitrary-width integers) and not the published
  `balanced38` / `libb38` pair.
- Not the `weave-num` seam or the gate.
- No `Traced` provenance layer and no `sqrt`/`ln`/`exp`/`cos`/`sin` in 0.1.0.
- This crate's Rust code is not Lean-verified as a whole and there is no
  external replication: the crate theorem pack is **PROVED**, not
  **ESTABLISHED**. The separate Lean research record above does not change
  this crate's 0.1.1 source or API.

## Tests

```sh
cargo build --locked --no-default-features
cargo test --locked --features std
cargo run --example exactness
cargo package --offline
```

The suite is 14 unit tests plus 4 theorem tests (the 65,536-row corpus, the
1,000-row termination check, the field laws and the `Approx` division case).
The independent Python lane is `oracle/theorems.py`.

0.1.1 is a documentation/assurance metadata patch: Rust source is unchanged
from 0.1.0; the unit/theorem tests remain 14 + 4.

## Contributing

Read `CONTRIBUTING.md` first. Code is welcome; claims need receipts. Report
vulnerabilities privately per `SECURITY.md`, not in a public issue.
Governance is in `GOVERNANCE.md`.

## License

MIT. The published `balanced38` / `libb38` pair remains a separate,
`i128`-bounded lane.
