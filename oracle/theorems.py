#!/usr/bin/env python3
"""Lane B — independent BCS theorem corpus.

Generates theorems.tsv for x = a/b, y = c/d with the four operations.
Expected values come from fractions.Fraction; expected flags come from the
operation law (max of the input flags; for division, max of x and the
reciprocal's denominator flag). The Rust lane must match every row.
"""

from fractions import Fraction
from math import gcd
from pathlib import Path


def regular(n: int) -> bool:
    if n == 0:
        return False
    n = abs(n)
    for p in (2, 3, 5):
        while n % p == 0:
            n //= p
    return n == 1


def flag(n: int) -> str:
    return "ExactRegular" if regular(n) else "ExactNonregular"


RANK = {"ExactRegular": 0, "ExactNonregular": 1, "Approx": 2}


def maxflag(a: str, b: str) -> str:
    return a if RANK[a] >= RANK[b] else b


def main() -> int:
    out = Path(__file__).resolve().parent.parent / "tests" / "theorems.tsv"
    rows = 0
    with out.open("w", encoding="utf-8") as f:
        for a in list(range(-8, 0)) + list(range(1, 9)):
            for b in range(1, 9):
                for c in list(range(-8, 0)) + list(range(1, 9)):
                    for d in range(1, 9):
                        x = Fraction(a, b)
                        y = Fraction(c, d)
                        xf = flag(x.denominator)
                        yf = flag(y.denominator)
                        for op in ("+", "-", "*", "/"):
                            if op == "+":
                                z = x + y
                                zf = maxflag(xf, yf)
                            elif op == "-":
                                z = x - y
                                zf = maxflag(xf, yf)
                            elif op == "*":
                                z = x * y
                                zf = maxflag(xf, yf)
                            else:
                                z = x / y
                                zf = maxflag(xf, flag(y.numerator))
                            f.write(
                                f"{op}\t{a}\t{b}\t{c}\t{d}\t"
                                f"{z.numerator}\t{z.denominator}\t{zf}\n"
                            )
                            rows += 1

    print(f"theorems.tsv rows: {rows}")
    regular_count = sum(1 for n in range(1, 1001) if regular(n))
    print(
        "termination rows: 1000 "
        f"regular: {regular_count} nonregular: {1000 - regular_count}"
    )
    print("spots:", {s: flag(Fraction(s).denominator) for s in ("1/3", "1/7", "1/30")})
    print("60/38:", flag(Fraction(60, 38).denominator))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
