# Changelog


## 0.1.1 — 20 December 2026

- Documentation/assurance metadata patch only; **Rust source/API unchanged**
  from 0.1.0.
- README/THEOREMS note the separate Lean 4 research record for the exact core,
  T1 regularity criterion, executable `is_regular`, one-way regular-denominator
  fractional reconstruction, conservative bounded-`u128` model, and narrow
  Aeneas/Charon refinement of `is_regular(u128)` only (trust boundary:
  Aeneas/Charon + hand-filled owned-array iterator externals).
- Labels remain **PROVED** (crate paper+code+tests) and **PROVEN (Lean model /
  bounded-scope refinement) / SUPPORTED** (research record), **not
  ESTABLISHED**; no full BCS arithmetic/digits/f64/`Approx`/exact
  overflow-guard claim.
- Tests unchanged: 14 unit + 4 theorem tests pass offline; package verifies
  offline.
## 0.1.0 — 10 December 2026

- Exact base-60 rationals: canonical sign, `u128` numerator and positive
  `u128` denominator, reduced.
- `Exactness`: `ExactRegular` (denominator primes 2, 3, 5), `ExactNonregular`
  (exact but non-terminating), `Approx` (bounded float window).
- Constructors `from_int`, `from_ratio`, `from_scribe_value`; exact
  `add`/`sub`/`mul`/`div_by_reciprocal`; base-60 `digits` and scribe display.
- `no_std` with `alloc`; **no normal dependencies**. The `std` feature is for
  the tests.
- Theorem pack T1–T4 (termination, field laws, canonical form, flag law):
  paper proofs + finite code checks; **PROVED**, not Lean, not ESTABLISHED.
  The checks include a 65,536-row `Fraction` corpus and a 1,000-row
  termination check.
- Limits: `u128`; overflow panics `BCS overflow`; zero divisor panics;
  non-regular digit windows truncate; `PartialEq` includes the exactness flag.
