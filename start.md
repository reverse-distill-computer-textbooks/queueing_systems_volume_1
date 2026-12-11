# Start here

What enters, what leaves, and what observation clock are you using? Before choosing an equation, distinguish attempted arrivals from admitted work, time samples from arrival or departure samples, and time in queue from total time in system. Use [the specification chapter](chapters/01.md) first, then choose a model whose assumptions match your measurements.

![One attempted stream becomes an admitted stream after blocking](diagrams/admission.svg)

- Start with [birth–death balance](chapters/03.md) for memoryless steps, [stages and networks](chapters/04.md) when service needs more state, and [M/G/1](chapters/05.md) when Poisson input meets variable service.
- Compare [G/M/m](chapters/06.md) and [G/G/1](chapters/08.md) before treating a time average as if it were the arrival-epoch law. The appendices refresh the transform and probability tools.

## Finite-buffer lab

[Python](examples/python/mm1k.py) · [Rust](examples/rust/mm1k.rs) · [Python tests](tests/test_mm1k.py) · [Detailed notes](examples/MM1K.md)

For M/M/1/K, K includes the job in service. Normalize the stationary birth–death weights; the finite chain can have an equilibrium even when nominal load exceeds one. With Poisson offered arrivals, the blocked fraction equals the stationary full-state probability. Little’s law uses the *admitted* rate. Check that rate against departures and against conditional FCFS sojourns. Both ports compare results with 96 independent uniformized finite-chain fixtures and test extreme offered load. This does not make infinite-buffer M/M/1 stable at that same load.

## Lindley trace lab

[Python](examples/python/lindley.py) · [Rust](examples/rust/lindley.rs) · [Python tests](tests/test_lindley.py)

For deterministic trace inputs, the next service starts at the later of its arrival and the previous departure. This is Lindley’s single-server recursion in event-time form. Arrivals [0, 1, 1, 7] and service times [3, 1, 2, 2] produce starts [0, 3, 4, 7] and departures [3, 4, 6, 9]. Waiting areas total 5 customer-time units; system areas total 13. Divide each area by the full window 9 for its average population, or divide the corresponding total residence by 4 and multiply by the realized rate 4/9. Both calculations give the same population.

This sample-path identity needs no stationarity but this simple form requires counting complete residence intervals in the observed window. Truncating before the drain or comparing a steady-state estimator with a single transient trace changes the calculation. The ports verify all 729 short traces on a finite input grid against an independent clock simulation and area enumeration.

## Diagnostic checklist

When a model looks wrong, first compare clocks, admission boundaries, and units. Then inspect service variability, correlations and overload behavior. If occupied service rate is fixed, adding unlimited backlog does not create capacity.
