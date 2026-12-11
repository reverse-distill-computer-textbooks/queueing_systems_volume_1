import unittest
import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/"examples/python"))
from mm1k import stationary,metrics

class MM1K(unittest.TestCase):
    def test_uniformized_chain(self):
        for a in (0.,.01,.5,.999999,1.,1.000001,2.,100.):
            for k in range(1,13):
                q=[1.]+[0.]*k
                for _ in range(5000):
                    r=[0.]*(k+1)
                    for i,x in enumerate(q):
                        u=a/(a+1) if i<k else 0.
                        d=1/(a+1) if i else 0.
                        if i<k:r[i+1]+=u*x
                        if i:r[i-1]+=d*x
                        r[i]+=(1-u-d)*x
                    q=r
                p=stationary(a,1,k)
                self.assertLess(max(abs(x-y) for x,y in zip(p,q)),1e-10)
                block,l,d,n,t=metrics(p,a,1)
                self.assertAlmostEqual(l,a*(1-block),places=10)
                self.assertAlmostEqual(l,d,places=10)
                if a:
                    self.assertAlmostEqual(t,sum((i+1)*x for i,x in enumerate(p[:-1]))/sum(p[:-1]),places=10)
                    self.assertAlmostEqual(n,l*t,places=10)
                else:self.assertIsNone(t)
    def test_extreme_congestion(self):
        p=stationary(1e150,1e-150,10000)
        self.assertEqual(p[-1],1.)
        self.assertAlmostEqual(metrics(p,1e150,1e-150)[1]/1e-150,1.,places=10)
