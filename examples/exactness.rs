//! Show the exactness bit on the four house spots.
use bcs60::{Exactness, BCS};

fn tag(e: Exactness) -> &'static str {
    match e {
        Exactness::ExactRegular => "ExactRegular",
        Exactness::ExactNonregular => "ExactNonregular",
        Exactness::Approx => "Approx",
    }
}

fn main() {
    for (label, v) in [
        ("1/3", BCS::from_ratio(1, 3)),
        ("1/7", BCS::from_ratio(1, 7)),
        ("1/30", BCS::from_ratio(1, 30)),
        ("60/38", BCS::from_ratio(60, 38)),
    ] {
        println!(
            "{label:6}  {:<16}  {}",
            tag(v.exactness()),
            v.to_sexagesimal(6)
        );
    }
}
