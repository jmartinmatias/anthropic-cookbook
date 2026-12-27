import unittest
from refund import refund


class Refunds(unittest.TestCase):
    def test_all_of_it(self):
        self.assertEqual(refund(2000, 0, 2000), 2000)

    def test_a_part(self):
        self.assertEqual(refund(2000, 0, 800), 800)

    def test_the_rest(self):
        self.assertEqual(refund(2000, 1200, 800), 800)

    def test_more_than_was_paid(self):
        self.assertEqual(refund(2000, 0, 2001), 0)

    def test_twice(self):
        self.assertEqual(refund(2000, 2000, 2000), 0)


unittest.main()
