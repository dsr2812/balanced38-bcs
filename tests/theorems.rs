use bcs60::{Exactness, BCS};
use std::fs;

fn tag(e: Exactness) -> &'static str {
    match e {
        Exactness::ExactRegular => "ExactRegular",
        Exactness::ExactNonregular => "ExactNonregular",
        Exactness::Approx => "Approx",
    }
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn same_value(a: &BCS, b: &BCS) -> bool {
    a.neg() == b.neg()
        && a.numerator() == b.numerator()
        && a.denominator() == b.denominator()
}

#[test]
fn corpus_values_and_flags() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/theorems.tsv");
    let text = fs::read_to_string(path).expect("theorems.tsv");
    let mut rows = 0u32;
    let mut mismatches = 0u32;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let p: Vec<&str> = line.split('\t').collect();
        assert_eq!(p.len(), 8, "row fields: {line}");
        let op = p[0];
        let a: i128 = p[1].parse().expect("a");
        let b: u128 = p[2].parse().expect("b");
        let c: i128 = p[3].parse().expect("c");
        let d: u128 = p[4].parse().expect("d");
        let want_num: i128 = p[5].parse().expect("num");
        let want_den: u128 = p[6].parse().expect("den");
        let want_flag = p[7];
        let x = BCS::from_ratio(a, b);
        let y = BCS::from_ratio(c, d);
        let got = match op {
            "+" => x.add(&y),
            "-" => x.sub(&y),
            "*" => x.mul(&y),
            "/" => x.div_by_reciprocal(&y),
            _ => panic!("op {op}"),
        };
        let want_neg = want_num < 0;
        let want_abs = want_num.unsigned_abs();
        let ok = got.neg() == want_neg
            && got.numerator() == want_abs
            && got.denominator() == want_den
            && tag(got.exactness()) == want_flag
            && gcd(got.numerator(), got.denominator()) == 1;
        if !ok {
            mismatches += 1;
            if mismatches <= 10 {
                eprintln!(
                    "MISMATCH {line} got neg={} num={} den={} flag={}",
                    got.neg(),
                    got.numerator(),
                    got.denominator(),
                    tag(got.exactness())
                );
            }
        }
        rows += 1;
    }
    println!("corpus rows: {rows} mismatches: {mismatches}");
    assert_eq!(mismatches, 0);
}

#[test]
fn termination_matches_regularity() {
    for n in 1..=1000u128 {
        let v = BCS::from_ratio(1, n);
        let regular = v.is_regular();
        let (_whole, frac) = v.digits(20);
        if n == 1 {
            assert!(regular);
            continue;
        }
        if regular {
            assert!(frac.len() < 20, "n={n} regular but did not terminate");
            let k = frac.len();
            let mut num = 0u128;
            for d in &frac {
                num = num.checked_mul(60).unwrap().checked_add(*d as u128).unwrap();
            }
            let den = 60u128.checked_pow(k as u32).unwrap();
            assert_eq!(num.checked_mul(n).unwrap(), den, "n={n} reconstruction");
        } else {
            assert_eq!(frac.len(), 20, "n={n} non-regular must not terminate");
        }
    }
}

#[test]
fn field_laws_hold_on_values() {
    let mut vals: Vec<BCS> = Vec::new();
    for a in -3i128..=3 {
        for b in 1u128..=3 {
            let x = BCS::from_ratio(a, b);
            if !same_value(&x, &BCS::from_int(0)) {
                vals.push(x);
            }
        }
    }
    let zero = BCS::from_int(0);
    let one = BCS::from_int(1);
    for x in &vals {
        assert!(same_value(&x.add(&zero), x));
        assert!(same_value(&x.mul(&one), x));
        assert!(same_value(&x.sub(x), &zero));
        assert!(same_value(&x.div_by_reciprocal(x), &one));
        for y in &vals {
            assert!(same_value(&x.add(y), &y.add(x)));
            assert!(same_value(&x.mul(y), &y.mul(x)));
            for z in &vals {
                assert!(same_value(&x.add(y).add(z), &x.add(&y.add(z))));
                assert!(same_value(&x.mul(y).mul(z), &x.mul(&y.mul(z))));
                assert!(same_value(&x.mul(&y.add(z)), &x.mul(y).add(&x.mul(z))));
            }
        }
    }
}

#[test]
fn approx_survives_division_and_is_canonical() {
    let approx = BCS::from_scribe_value(1.5);
    let one = BCS::from_int(1);
    assert_eq!(approx.exactness(), Exactness::Approx);
    assert_eq!(gcd(approx.numerator(), approx.denominator()), 1);
    assert_eq!(one.div_by_reciprocal(&approx).exactness(), Exactness::Approx);
    assert_eq!(approx.add(&one).exactness(), Exactness::Approx);
    assert_eq!(approx.mul(&one).exactness(), Exactness::Approx);
    assert_eq!(one.div_by_reciprocal(&approx).to_sexagesimal(4), "0;40");
}
