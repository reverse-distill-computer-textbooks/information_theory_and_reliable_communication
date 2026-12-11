from itertools import combinations
from unittest import TestCase

from examples.parity import decode, encode


class Parity(TestCase):
    def test_distance_and_masks_of_weight_at_most_two(self):
        words = [encode(x) for x in range(16)]
        self.assertEqual(min((a ^ b).bit_count() for a, b in combinations(words, 2)), 4)
        for p, word in enumerate(words):
            self.assertEqual(decode(word), ("clean", p))
            for i in range(8):
                self.assertEqual(decode(word ^ (1 << i)), ("corrected", p))
            for i, j in combinations(range(8), 2):
                self.assertEqual(decode(word ^ (1 << i) ^ (1 << j)), ("detected", None))

    def test_three_errors_escape_the_guarantee(self):
        self.assertEqual(decode(encode(0) ^ 0b111), ("corrected", 1))

    def test_invalid_width(self):
        with self.assertRaises(ValueError):
            encode(16)
        with self.assertRaises(ValueError):
            decode(256)
