# Theorems — exact base-60 rationals

**Status (this crate's theorem pack):** **PROVED** — paper proofs plus finite
code checks. The Rust source is unchanged in 0.1.1. **Not ESTABLISHED** — no
external independent replication yet.

**Separate Lean research record (not part of this crate):** a Lean 4 record
contains an exact-core model, the T1 regularity criterion, the executable
`is_regular` factor-strip model, one-way regular-denominator fractional
reconstruction, a conservative bounded-`u128` precondition model, and a
narrow Aeneas/Charon refinement of `is_regular(u128)` only. Label: **PROVEN
(Lean model / bounded-scope refinement) / SUPPORTED**, **not ESTABLISHED**.
Trust boundary: Aeneas/Charon translation plus hand-filled owned-array
iterator externals; regeneration is not rerun by the gate. No full BCS
arithmetic, digits, `f64`/`Approx`, or exact overflow-guard refinement is
claimed.

The subject is `BCS`: a canonical pair `(neg, num, den)` representing
`(-1)^neg · num/den`, with `num, den : u128`, `den > 0`, `gcd(num, den) = 1`.
The honesty flag is `Exactness`.

## T1 — Termination

Let `p/q` be a reduced rational with `q > 0`. The base-60 expansion of `p/q`
terminates after `k` fractional places iff `q` divides `60^k`.

*Proof.* A terminating expansion is a finite sum
`N + d_1/60 + … + d_k/60^k = (N·60^k + d_1·60^{k−1} + … + d_k)/60^k`, so
`p/q = M/60^k` and `q | 60^k`. Conversely, if `q | 60^k`, then
`p/q = (p·(60^k/q))/60^k`; writing the numerator in base 60 gives the finite
digits. The digit algorithm (multiply the remainder by 60, emit the quotient,
repeat) is exactly this expansion, so it reaches remainder zero at or before
`k` and the digits reconstruct the value.

Since `60 = 2^2·3·5`, `q | 60^k` for some `k` iff every prime factor of `q`
is in `{2, 3, 5}`. `is_regular(q)` divides out 2, 3 and 5 and returns
`q == 1`, so it is true exactly for the terminating denominators.
`ExactRegular` is set from `is_regular(den)`; the flag is the termination
theorem, not a convention. If `q` has a prime outside the set, no `k` exists,
so no finite base-60 expansion equals `p/q`.

**Code check:** 1,000 rows. 86 regular denominators terminate and reconstruct
exactly; 914 non-regular fill the 20-place window; 0 failures.

## T2 — Field laws

`add` reduces the common denominator by `gcd(den_a, den_b)`, cross-multiplies,
adds/subtracts the numerators, and reduces the result. `mul` cross-cancels,
multiplies and reduces. `div_by_reciprocal(x, y)` multiplies `x` by
`den_y/num_y` (refused for `num_y = 0`). Each is the exact rational operation
on the represented values. The field axioms — identity, commutativity,
associativity, inverse, distributivity — therefore hold whenever the `u128`
intermediates fit; an overflow panics loudly rather than wrapping.

**Side condition.** The type is `u128`-bounded. The theorem is conditional on
the operations not panicking; it is not an unbounded-rational theorem.

**Code check:** a 65,536-row corpus against Python `fractions.Fraction`
(x = a/b, y = c/d, four operations, signed `a` and `c`), 0 mismatches; the
field-law identities on a small grid; `weave-num` 194/194.

## T3 — Canonical form

- `from_int(n)` has `den = 1`; zero is `num = 0`, `den = 1`, `neg = false`.
- `from_ratio(num, den)` divides both by `gcd(num, den)`, keeps `den > 0`
  and separates the sign.
- `add` reduces the common denominator and divides the final numerator and
  denominator by their gcd; a zero numerator becomes `0/1` and the sign is
  forced to `false`.
- `mul` cross-cancels and reduces; a zero product also forces `neg = false`.
- `sub` is `add` with the sign flipped; `div_by_reciprocal` multiplies by the
  reciprocal and `mul` reduces the result.
- `from_scribe_value` divides the float-derived numerator and denominator by
  their gcd; the `Approx` flag remains.

By induction on the expression, every exact result is reduced with a positive
denominator and a separate sign. Zero has one canonical sign.

**Nuance:** `BCS`'s derived `PartialEq` includes the `Exactness` flag. The
canonical `(neg, num, den)` is unique for the value; two values with the same
rational but different flags are not `==`. The field laws are **value laws**;
the tests compare the triple and treat the flag separately under T4.

## T4 — Flag law

`combine_flags` returns the greater flag under
`ExactRegular < ExactNonregular < Approx`, i.e. the maximum. `add` and `mul`
set the result flag to the `combine_flags` of the operands, so their flag is
`max` by definition.

`div_by_reciprocal(x, y)` builds the reciprocal flag as follows:

- if `y` is `Approx`, the reciprocal is `Approx`;
- otherwise the reciprocal is `den_y/num_y`, whose denominator is `num_y`;
  its flag is `ExactRegular` iff `is_regular(num_y)`, else
  `ExactNonregular`.

The final `mul` combines `x`'s flag with the reciprocal flag, so the division
flag is `max(exactness(x), exactness(1/y))`. `Approx` is the greatest flag, so
it dominates. This is the honesty-bit algebra: an approximate input cannot
mint an exact result.

**Code check:** the 65,536-row flag corpus; `1/1.5 = 0;40` is `Approx`;
`Approx` additions and multiplications stay `Approx`.

## What this does not show

- This crate's Rust implementation is not Lean-verified; the separate research
  Lean models above are not a full Rust refinement.
- The `u128` overflow condition is explicit; the operations panic on
  overflow.
- The corpus checks are finite; the general claims are the paper proofs.
- **PROVED** is the label; **ESTABLISHED** requires external independent
  replication, which this pack does not have.

## Code checks

- `tests/theorems.rs` — the 65,536-row value/flag corpus, the 1,000-row
  termination check, the field laws and the `Approx` regression.
- `oracle/theorems.py` — the independent Python `Fraction` lane that
  generates `tests/theorems.tsv`.
- The crate's unit tests cover the reciprocal table, the flags, YBC 7289,
  division, the giant add, canonical zero and the scribe window.

## Boundary

Paper proofs plus finite code checks. Not Lean-verified as a crate, not
ESTABLISHED. The `u128` bound is part of the type, not a hidden assumption.
