"""Capacity includes the customer in service."""
import math

def stationary(arrival, service, k):
    if not (math.isfinite(arrival) and math.isfinite(service) and arrival >= 0 and service > 0 and 1 <= k <= 100000):
        raise ValueError("invalid rates or capacity")
    if arrival == 0:
        return [1.] + [0.] * k
    slope = math.log(arrival) - math.log(service)
    anchor = k if slope > 0 else 0
    w = [math.exp((i-anchor)*slope) for i in range(k+1)]
    return [x/sumw for sumw in [sum(w)] for x in w]

def metrics(p, arrival, service):
    accepted = arrival * sum(p[:-1])
    busy = sum(p[1:])
    length = sum(i*x for i,x in enumerate(p))
    return p[-1], accepted, busy*service, length, length/accepted if accepted else None

if __name__ == "__main__":
    p = stationary(2, 1, 3)
    print("blocking, admitted, completed, mean count, mean sojourn:")
    print(" ".join(f"{x:.6f}" for x in metrics(p,2,1)))
