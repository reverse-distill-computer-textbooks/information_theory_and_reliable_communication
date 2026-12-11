"""Finite-channel Blahut–Arimoto with an information-radius stopping bound."""
from math import isfinite, exp2, log2
from typing import NamedTuple


class Estimate(NamedTuple):
    lower: float
    upper: float
    prior: list[float]
    iterations: int


def capacity(rows, tolerance=1e-9, max_iterations=100_000):
    """Approximate C in bits/use; return the interval even if the cap is reached."""
    if not isfinite(tolerance) or tolerance <= 0 or max_iterations < 1:
        raise ValueError("positive finite tolerance and iteration cap required")
    if not rows or not rows[0] or any(len(r) != len(rows[0]) for r in rows):
        raise ValueError("a nonempty rectangular transition matrix is required")
    channel = []
    for row in rows:
        if any(not isfinite(x) or x < 0 for x in row) or abs(sum(row) - 1) > 1e-12:
            raise ValueError("each row must be a probability mass function")
        channel.append([x / sum(row) for x in row])
    n = len(channel)
    p = [1 / n] * n
    for i in range(1, max_iterations + 1):
        q = [sum(px * w for px, w in zip(p, col)) for col in zip(*channel)]
        d = [sum(w * (log2(w) - log2(qy)) for w, qy in zip(row, q) if w > 0)
             for row in channel]
        lower = max(0.0, sum(px * di for px, di in zip(p, d)))
        upper = max(lower, max(d))
        if upper - lower <= tolerance or i == max_iterations:
            return Estimate(lower, upper, p, i)
        v = [log2(px) + di for px, di in zip(p, d)]
        top = max(v)
        # Keep a positive prior even when a dominated input becomes negligible.
        weights = [exp2(max(vi - top, -1000.0)) for vi in v]
        z = sum(weights)
        p = [w / z for w in weights]


if __name__ == "__main__":
    a = capacity([[1.0, 0.0], [0.25, 0.75]])
    print(f"capacity={a.lower:.6f} bits/use P(X=1)={a.prior[1]:.6f}")
    print(f"gap<1e-8: {str(a.upper - a.lower < 1e-8).lower()}")
