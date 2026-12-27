import sys
import unittest

sys.path.insert(0, "code")
from orders import two_at_once


class Orders(unittest.TestCase):
    def test_two_at_once_get_two_numbers(self):
        self.assertEqual(two_at_once(100), (101, 102))


unittest.main()
