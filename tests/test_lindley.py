from itertools import product
from pathlib import Path
import sys
import unittest

sys.path.insert(0,str(Path(__file__).resolve().parents[1] / "examples/python"))
from lindley import lindley, population_area


class LindleyTests(unittest.TestCase):
    def test_finite_grid(self):
        for g in product(range(3), repeat=3):
            a = [sum(g[:i+1]) for i in range(3)]
            for s in product(range(1,4), repeat=3):
                b, d = lindley(a, s)
                expected, busy = [], 0
                for t in range(a[-1]+10):
                    if not busy and len(expected)<3 and a[len(expected)] <= t:
                        busy = s[len(expected)]
                        expected.append(t)
                    busy = max(0,busy-1)
                self.assertEqual(b,expected)
                for end in (b, d):
                    sum_residence = sum(y-x for x,y in zip(a,end))
                    occupancy = sum(x<=t<y for t in range(d[-1]) for x,y in zip(a,end))
                    self.assertEqual(population_area(a,end),sum_residence)
                    self.assertEqual(occupancy,sum_residence)

    def test_edges(self):
        self.assertEqual(lindley([],[]),([],[]))
        for a,s in [([2,1],[1,1]), ([0],[0]), ([-1],[1]), ([],[1])]:
            with self.assertRaises(ValueError):
                lindley(a,s)
