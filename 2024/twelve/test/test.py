from collections import defaultdict
import unittest

from twelve.dayTwelve import floodFill, partOneDay12, partTwoDay12

class TestDayTwelve(unittest.TestCase):
    def test_floodFill(self):
        self.assertEqual(floodFill(['AABCC'], (0,0), 'A', defaultdict(bool)), (2, 6))
        self.assertEqual(floodFill(['AABCC'], (0,2), 'B', defaultdict(bool)), (1, 4))
        self.assertEqual(floodFill(['AABCC'], (0,3), 'C', defaultdict(bool)), (2, 6))
        self.assertEqual(floodFill(['AABCC', 'AADDD'], (0,0), 'A', defaultdict(bool)), (4, 8))

    def test_partOne(self):
        self.assertEqual(partOneDay12('twelve/test/test.txt'), 1930)
    
    def test_partTwo(self):
        self.assertEqual(partTwoDay12('twelve/test/test.txt'), 1206)

if __name__ == "__main__":
    unittest.main()