# Changelog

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
