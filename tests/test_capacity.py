from math import log2
from unittest import TestCase

from examples.capacity import capacity


def h(p):
    return -sum(x * log2(x) for x in (p, 1 - p) if x > 0)


class Capacity(TestCase):
    def check_bounds(self, rows, exact):
        low, high, prior, _ = capacity(rows)
        self.assertLessEqual(low - 1e-12, exact)
        self.assertLessEqual(exact, high + 1e-12)
        self.assertLessEqual(high - low, 1.001e-9)
        self.assertAlmostEqual(sum(prior), 1.0)

    def test_symmetric_erasure_and_zero(self):
        for i in range(21):
            p = i / 20
            self.check_bounds([[1-p,p], [p,1-p]], 1-h(p))
            self.check_bounds([[1-p,0,p], [0,1-p,p]], 1-p)
        self.check_bounds([[0.25,0.75,0], [0.25,0.75,0]], 0)

    def test_binary_entropy_oracle(self):
        for i in range(6):
            for j in range(6):
                a, b = i/5, j/5
                exact = 0.0
                if i != j:
                    q = 1 / (1 + 2 ** ((h(b)-h(a))/(b-a)))
                    p = (q-a)/(b-a)
                    self.assertTrue(0 <= p <= 1)
                    exact = h(q) - (1-p)*h(a) - p*h(b)
                self.check_bounds([[1-a,a],[1-b,b]], exact)

    def test_reports_cap_and_invalid_matrices(self):
        e = capacity([[1.0,0.0],[0.25,0.75]],1e-12,1)
        self.assertGreater(e.upper-e.lower,1e-12)
        self.assertEqual(e.iterations,1)
        for rows in ([], [[0.4,0.7]], [[0.9,0.1],[1]], [[float("nan"),0]]):
            with self.assertRaises(ValueError):
                capacity(rows)
