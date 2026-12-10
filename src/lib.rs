//! Exact base-60 rationals with the honesty bit.
//!
//! `BCS` is a canonical exact rational — a sign, a `u128` numerator and a
//! positive `u128` denominator — that also records whether its base-60
//! expansion terminates. [`Exactness`] is that honesty bit.
//!
//! The exact core has no normal dependencies and is `no_std` with `alloc`.
//! The `std` feature is used by the tests; the exact source does not need it.
//!
//! The theorem pack is paper proofs plus finite code checks: termination,
//! field laws, canonical form and the flag law. See `THEOREMS.md`. The label
//! is `PROVED`, not Lean and not ESTABLISHED.

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![deny(missing_docs)]
extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// The honesty bit. Every [`BCS`] value carries one, and operations
/// combine by "the weaker flag wins" (APPROX dominates).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Exactness {
    /// Denominator's prime factors ⊆ {2,3,5}: terminates in base-60.
    ExactRegular,
    /// Exactly representable as a rational, but non-terminating in base-60.
    ExactNonregular,
    /// Not claimed exact anywhere (e.g. a scribe's table value for an
    /// irrational root): the digits are a bounded window, honestly flagged.
    Approx,
}

/// Is `n` a regular number (all prime factors in {2,3,5})? This is the
/// scribes' own word for their division-friendly numbers. Zero is not
/// regular: it has no reciprocal and is refused rather than factored.
pub fn is_regular(n: u128) -> bool {
    if n == 0 {
        // Zero is divisible by every prime, has no reciprocal, and would
        // otherwise spin forever in the factor loop below.
        return false;
    }
    let mut n = n;
    for p in [2u128, 3, 5] {
        while n % p == 0 {
            n /= p;
        }
    }
    n == 1
}

/// Greatest common divisor for the u128 numerator/denominator pair.
fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// The exact sexagesimal number: an exact rational that *wears* its
/// base-60 digits and its honesty flag. `den == 0` is unreachable by
/// construction (every constructor divides by zero away — loudly).
///
/// Equality derives over all fields, including [`Exactness`]. Two values
/// with the same rational but different honesty flags are not `==`; compare
/// [`BCS::neg`], [`BCS::numerator`] and [`BCS::denominator`] for value
/// equality.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BCS {
    neg: bool,
    num: u128,
    den: u128,
    exactness: Exactness,
}

impl BCS {
    /// Exact integer. Always EXACT_REGULAR (denominator 1).
    pub fn from_int(n: i128) -> Self {
        let neg = n < 0;
        Self { neg, num: n.unsigned_abs(), den: 1, exactness: Exactness::ExactRegular }
    }

    /// Exact rational num/den, reduced. Flag derived from the denominator:
    /// regular → EXACT_REGULAR, else EXACT_NONREGULAR.
    pub fn from_ratio(num: i128, den: u128) -> Self {
        assert!(den != 0, "BCS: the void-divide (den 0) is refused, not fudged");
        let neg = num < 0;
        let (mut a, mut b) = (num.unsigned_abs(), den);
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let (n, d) = (num.unsigned_abs() / a, den / a);
        let ex = if is_regular(d) { Exactness::ExactRegular } else { Exactness::ExactNonregular };
        Self { neg, num: n, den: d, exactness: ex }
    }

    /// A scribe's table value: digits known to a window, honestly APPROX
    /// by declaration — the flag is part of the provenance, not derived
    /// from the denominator.
    ///
    /// Non-finite values (NaN and ±infinity) return the zero Approx window;
    /// they are not a meaningful quantity. Use a finite value.
    pub fn from_scribe_value(value: f64) -> Self {
        if value == 0.0 || !value.is_finite() {
            // The float zero (and any non-finite value) is the zero window.
            return Self { neg: false, num: 0, den: 1, exactness: Exactness::Approx };
        }
        let neg = value < 0.0;
        let bits = value.abs().to_bits();
        let mantissa = (bits & ((1u64 << 52) - 1)) | (1u64 << 52);
        let exp = ((bits >> 52) & 0x7ff) as i64 - 1075;
        let (n, d) = if exp >= 0 {
            ((mantissa as u128) << exp, 1u128)
        } else {
            match 1u128.checked_shl((-exp) as u32) {
                Some(pow) => (mantissa as u128, pow),
                None => {
                    let shift = (-exp) as u32 - 127;
                    if shift >= 53 {
                        (1, 1u128 << 127)
                    } else {
                        (mantissa as u128 >> shift, 1u128 << 127)
                    }
                }
            }
        };
        let g = gcd(n, d);
        Self { neg, num: n / g, den: d / g, exactness: Exactness::Approx }
    }

    /// The sign bit; zero is always `false`.
    pub fn neg(&self) -> bool {
        self.neg
    }

    /// The reduced numerator magnitude.
    pub fn numerator(&self) -> u128 {
        self.num
    }

    /// The positive reduced denominator.
    pub fn denominator(&self) -> u128 {
        self.den
    }

    /// The honesty flag carried by this value.
    pub fn exactness(&self) -> Exactness {
        self.exactness
    }

    /// Whether the denominator is regular (`{2, 3, 5}` only).
    pub fn is_regular(&self) -> bool {
        is_regular(self.den)
    }

    /// Approximate float (the flag stays the authority, not this).
    pub fn to_f64(&self) -> f64 {
        let v = self.num as f64 / self.den as f64;
        if self.neg { -v } else { v }
    }

    /// The base-60 digits: (whole, frac). Terminates exactly for regular
    /// values within `max_places`; otherwise truncates at the window edge
    /// and the caller knows the flag is NOT ExactRegular.
    pub fn digits(&self, max_frac_places: usize) -> (Vec<u8>, Vec<u8>) {
        let mut whole = Vec::new();
        let mut n = self.num / self.den;
        if n == 0 {
            whole.push(0);
        } else {
            loop {
                whole.push((n % 60) as u8);
                n /= 60;
                if n == 0 {
                    break;
                }
            }
            whole.reverse();
        }
        let mut frac = Vec::new();
        let mut r = self.num % self.den;
        for _ in 0..max_frac_places {
            if r == 0 {
                break;
            }
            r *= 60;
            frac.push((r / self.den) as u8);
            r %= self.den;
        }
        (whole, frac)
    }

    /// Scribe notation: `1;24,51,10` — semicolon at the radix, commas
    /// between sexagesimal digits.
    pub fn to_sexagesimal(&self, max_frac_places: usize) -> String {
        let (whole, frac) = self.digits(max_frac_places);
        let mut s = String::new();
        if self.neg {
            s.push('-');
        }
        for (i, d) in whole.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!("{d}"));
        }
        s.push(';');
        for (i, d) in frac.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!("{d}"));
        }
        s
    }

    /// The scribes' division: a ÷ b = a × 1/b. The divisor's regularity
    /// decides the flag, exactly as the reciprocal tables did.
    pub fn div_by_reciprocal(&self, other: &BCS) -> BCS {
        assert!(other.num != 0, "BCS: divide by the void is refused (VOID_LIMIT heritage)");
        let recip = BCS {
            // The reciprocal of a negative value is negative.
            neg: other.neg,
            num: other.den,
            den: other.num,
            // Approx must survive the reciprocal: dividing by an approximate
            // value cannot mint an exact flag. Exact values keep the
            // regularity of the reciprocal's own denominator.
            exactness: if other.exactness == Exactness::Approx {
                Exactness::Approx
            } else if is_regular(other.num) {
                Exactness::ExactRegular
            } else {
                Exactness::ExactNonregular
            },
        };
        self.mul(&recip)
    }

    fn combine_flags(a: Exactness, b: Exactness) -> Exactness {
        // PartialOrd: ExactRegular < ExactNonregular < Approx.
        if a > b {
            a
        } else {
            b
        }
    }

    fn cross(neg_a: bool, num_a: u128, den_a: u128, neg_b: bool, num_b: u128, den_b: u128, mul: bool) -> (bool, u128, u128) {
        // Cross-cancel to minimize overflow: divide shared factors before multiplying
        let g1 = gcd(num_a, den_b);
        let num_a = num_a / g1;
        let den_b = den_b / g1;
        let g2 = gcd(den_a, num_b);
        let den_a = den_a / g2;
        let num_b = num_b / g2;
        let (n, d) = if mul {
            (num_a.checked_mul(num_b).expect("BCS overflow"), den_a.checked_mul(den_b).expect("BCS overflow"))
        } else {
            (num_a.checked_mul(den_b).expect("BCS overflow"), den_a.checked_mul(num_b).expect("BCS overflow"))
        };
        let (mut a, mut b) = (n, d);
        while b != 0 {
            let r = a % b;
            a = b;
            b = r;
        }
        let (n, d) = (n / a, d / a);
        (neg_a != neg_b, n, d)
    }

    /// Exact product; the result is reduced and carries the weaker flag.
    pub fn mul(&self, other: &BCS) -> BCS {
        let (neg, n, d) = Self::cross(self.neg, self.num, self.den, other.neg, other.num, other.den, true);
        // Zero has one canonical sign: false.
        let neg = n != 0 && neg;
        BCS { neg, num: n, den: d, exactness: Self::combine_flags(self.exactness, other.exactness) }
    }

    /// Exact sum; the common denominator is reduced before cross-multiplying.
    ///
    /// # Panics
    ///
    /// Panics with `BCS overflow` if an intermediate does not fit in `u128`.
    pub fn add(&self, other: &BCS) -> BCS {
        // Reduce the common denominator first: a sum that fits after reduction
        // must not overflow the intermediate.
        let g = gcd(self.den, other.den);
        let da = self.den / g;
        let db = other.den / g;
        let l = self.num.checked_mul(db).expect("BCS overflow");
        let r = other.num.checked_mul(da).expect("BCS overflow");
        let d = da.checked_mul(other.den).expect("BCS overflow");
        let (n, neg) = match (self.neg, other.neg) {
            (false, false) => (l.checked_add(r).expect("BCS overflow"), false),
            (true, true) => (l.checked_add(r).expect("BCS overflow"), true),
            (false, true) => {
                if l >= r {
                    (l - r, false)
                } else {
                    (r - l, true)
                }
            }
            (true, false) => {
                if l >= r {
                    (l - r, true)
                } else {
                    (r - l, false)
                }
            }
        };
        let g = gcd(n, d);
        // Zero has one canonical sign: false. A negative cancellation
        // (x + (-x)) must not leave a negative zero.
        let neg = n != 0 && neg;
        BCS { neg, num: n / g, den: d / g, exactness: Self::combine_flags(self.exactness, other.exactness) }
    }

    /// Exact difference (`self + (-other)`), with the same overflow rule as
    /// [`BCS::add`].
    pub fn sub(&self, other: &BCS) -> BCS {
        self.add(&BCS { neg: !other.neg, num: other.num, den: other.den, exactness: other.exactness })
    }

}

impl fmt::Display for BCS {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_sexagesimal(12))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(n: u128) -> BCS {
        BCS::from_int(1).div_by_reciprocal(&BCS::from_int(n as i128))
    }

    #[test]
    fn the_scribes_reciprocal_table_is_exact() {
            assert_eq!(rec(2).to_sexagesimal(4), "0;30");
        assert_eq!(rec(3).to_sexagesimal(4), "0;20");
        assert_eq!(rec(4).to_sexagesimal(4), "0;15");
        assert_eq!(rec(5).to_sexagesimal(4), "0;12");
        assert_eq!(rec(6).to_sexagesimal(4), "0;10");
        assert_eq!(rec(8).to_sexagesimal(4), "0;7,30");
        assert_eq!(rec(9).to_sexagesimal(4), "0;6,40");
        assert_eq!(rec(10).to_sexagesimal(4), "0;6");
        assert_eq!(rec(12).to_sexagesimal(4), "0;5");
        assert_eq!(rec(15).to_sexagesimal(4), "0;4");
    }

    #[test]
    fn nonregular_numbers_flag_themselves() {
        for n in [7u128, 11, 13, 17] {
            let r = rec(n);
            assert_eq!(r.exactness(), Exactness::ExactNonregular, "1/{n} must flag NON-REGULAR");
            assert!(!r.is_regular());
        }
        for n in [2u128, 3, 4, 5, 6, 8, 9, 10, 12, 15] {
            assert_eq!(rec(n).exactness(), Exactness::ExactRegular, "1/{n} must flag REGULAR");
        }
    }

    #[test]
    fn zero_is_not_regular_and_does_not_loop() {
        // Zero has no reciprocal. Before the guard this call never returned.
        assert!(!is_regular(0));
        // The BCS value zero has denominator 1, which is still regular;
        // regularity is a property of the denominator, not the numerator.
        assert!(BCS::from_ratio(0, 1).is_regular());
    }

    #[test]
    fn ybc_7289_the_scribes_root_of_two() {
        // The famous tablet: √2 ≈ 1;24,51,10, error 6.0e-7. The tablet's
        // VALUE is a regular rational (den 60³ = 2⁶·3³·5³) — the
        // non-exactness lives in what it approximates, not in the digits.
        // The scribe-window flag for such readings is `from_scribe_value`.
        let scribe = BCS::from_ratio(1 * 60 * 60 * 60 + 24 * 60 * 60 + 51 * 60 + 10, 60 * 60 * 60);
        assert_eq!(scribe.to_sexagesimal(3), "1;24,51,10");
        let root2 = 2.0_f64.sqrt();
        let err = (scribe.to_f64() - root2).abs();
        assert!(err < 6.0e-7, "YBC 7289 error {err} exceeds the tablet's claim");
        assert_eq!(scribe.exactness(), Exactness::ExactRegular);
        // The same reading, taken as a bounded scribe window, flags APPROX:
        let window = BCS::from_scribe_value(1.41421356);
        assert_eq!(window.exactness(), Exactness::Approx);
    }

    #[test]
    fn flags_propagate_weaker_wins() {
        let a = rec(4); // EXACT_REGULAR
        let b = rec(7); // EXACT_NONREGULAR
        let c = a.mul(&b);
        assert_eq!(c.exactness(), Exactness::ExactNonregular, "non-regular must dominate");
        let approx = BCS::from_scribe_value(1.41421356);
        assert_eq!(approx.mul(&a).exactness(), Exactness::Approx, "APPROX dominates everything");
    }

    #[test]
    fn division_goes_through_the_reciprocal_like_the_scribes() {
        // 7 ÷ 4 = 7 × 1/4 = 1;45 — exact, regular denominator.
        let q = BCS::from_int(7).div_by_reciprocal(&BCS::from_int(4));
        assert_eq!(q.to_sexagesimal(4), "1;45");
        assert_eq!(q.exactness(), Exactness::ExactRegular);
    }

    #[test]
    fn reciprocal_of_a_negative_is_negative() {
        // 10 / -5 = -2. The reciprocal must carry the divisor's sign.
        let q = BCS::from_int(10).div_by_reciprocal(&BCS::from_int(-5));
        assert_eq!(q, BCS::from_int(-2));
    }

    #[test]
    fn zero_times_negative_is_canonical_zero() {
        let z = BCS::from_int(0).mul(&BCS::from_int(-5));
        assert_eq!(z, BCS::from_int(0));
        assert!(!z.neg());
    }

    #[test]
    fn scribe_zero_is_zero() {
        let z = BCS::from_scribe_value(0.0);
        assert_eq!((z.numerator(), z.denominator()), (0, 1));
        assert!(!z.neg());
        assert_eq!(z.exactness(), Exactness::Approx);
    }

    #[test]
    fn negative_cancellation_has_canonical_zero() {
        let x = BCS::from_int(-5);
        let z = x.sub(&x);
        assert_eq!(z, BCS::from_int(0));
        assert!(!z.neg());
        assert_eq!((z.numerator(), z.denominator()), (0, 1));
    }

    #[test]
    fn division_by_an_approx_value_is_approx() {
        // 1 / 1.5 = 2/3 = 0;40. The input is a scribe window (Approx);
        // the result must not be minted as ExactRegular.
        let approx = BCS::from_scribe_value(1.5);
        let q = BCS::from_int(1).div_by_reciprocal(&approx);
        assert_eq!(q.exactness(), Exactness::Approx);
        assert_eq!(q.to_sexagesimal(4), "0;40");
    }

    #[test]
    fn arithmetic_is_exact_rational() {
        // 0;30 + 0;20 = 0;50 (1/2 + 1/3 = 5/6)
        let s = rec(2).add(&rec(3));
        assert_eq!(s.to_sexagesimal(4), "0;50");
        assert_eq!((s.numerator(), s.denominator()), (5, 6));
        // 1 − 0;7,30 = 0;52,30 (1 − 1/8 = 7/8)
        let d = BCS::from_int(1).sub(&rec(8));
        assert_eq!(d.to_sexagesimal(4), "0;52,30");
    }

    #[test]
    fn giant_half_plus_half_reduces_before_summing() {
        // i128::MAX / 2 + i128::MAX / 2 = i128::MAX. The old add computed
        // l + r before reducing, which overflowed u128 and wrapped in release.
        let x = BCS::from_ratio(i128::MAX, 2);
        let sum = x.add(&x);
        assert_eq!(sum, BCS::from_int(i128::MAX));
        assert_eq!(
            (sum.numerator(), sum.denominator()),
            (i128::MAX as u128, 1)
        );
    }

    #[test]
    fn scribe_values_are_reduced() {
        let x = BCS::from_scribe_value(2.0);
        assert_eq!(gcd(x.numerator(), x.denominator()), 1);
    }


}

