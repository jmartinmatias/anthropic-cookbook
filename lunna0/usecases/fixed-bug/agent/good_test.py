import unittest
from price import price


class Bug(unittest.TestCase):
    def test_a_huge_discount(self):
        self.assertEqual(price(1000, 120), 500)
