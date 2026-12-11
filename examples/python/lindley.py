"""Exact integer-time FCFS trace and backlog integrals (including final drain)."""


def lindley(arrival, service):
    if len(arrival) != len(service) or any(x < 0 for x in arrival) or any(x <= 0 for x in service):
        raise ValueError("need nonnegative arrivals and positive services")
    if any(a > b for a, b in zip(arrival, arrival[1:])):
        raise ValueError("arrivals must be sorted")
    # Last departure acts as the outstanding workload at each arrival.
    finish = 0
    starts, ends = [], []
    for a, s in zip(arrival, service):
        start = max(a, finish)
        finish = start + s
        starts.append(start)
        ends.append(finish)
    return starts, ends


def population_area(first, last):
    events = sorted([(a, 1) for a in first] + [(b, -1) for b in last])
    prior = level = total = 0
    for t, delta in events:
        total += (t - prior) * level
        prior, level = t, level + delta
    assert level == 0
    return total


if __name__ == "__main__":
    a, s = [0, 1, 1, 7], [3, 1, 2, 2]
    b, d = lindley(a, s)
    print("starts:", b)
    print("departures:", d)
    print("queue area:", population_area(a, b))
    print("system area:", population_area(a, d))
