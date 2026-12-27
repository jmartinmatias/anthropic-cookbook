"""The tests that were there before the bug was reported."""
import sys
import unittest

sys.path.insert(0, "code")
from price import price


class Old(unittest.TestCase):
    def test_no_discount(self):
        self.assertEqual(price(1000, 0), 1000)

    def test_ten_percent(self):
        self.assertEqual(price(1000, 10), 900)

    def test_part_of_a_cent(self):
        self.assertEqual(price(999, 10), 900)


unittest.main()
