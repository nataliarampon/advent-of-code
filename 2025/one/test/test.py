import unittest
from one.dayOne import partOneDay01

class TestDayOne(unittest.TestCase):
    def test_partOne(self):
        self.assertEqual(partOneDay01('one/test/test.txt'), 3)

if __name__ == "__main__":
    unittest.main()