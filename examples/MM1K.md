# A finite buffer can be stable even above load one

M/M/1/K admits Poisson arrivals at rate λ when occupancy is below K. A busy server completes at exponential rate μ. K counts service plus waiting. Neighbor balance gives p[i+1]/p[i]=λ/μ, and log weights shifted by their maximum avoid overflow or a cancellation-prone geometric sum near load one.

Poisson offered arrivals see time averages; thus p[K] is blocking probability, and admitted throughput is λ times the sum of p[0:K], not λ. Summing the lower probabilities directly also avoids subtracting a rounded p[K] from one. Departures occur at μ times busy probability. Little's law gives mean sojourn conditional on admission; a second calculation averages (i+1)/μ over the occupancy seen by admitted arrivals under FCFS. Sojourn is undefined if rate zero.

For λ=2, μ=1, K=3, stationary weights are 1:2:4:8. Blocking is 8/15, throughput 14/15, mean count 34/15, and mean admitted sojourn 17/7. Increasing the buffer may reduce blocking but increase delay.

[Python](python/mm1k.py) · [Rust](rust/mm1k.rs). The tests independently advance a uniformized finite chain from empty for 5,000 steps on 96 parameter sets (including critical load), check throughput and admitted sojourn, and include an extreme congestion case. This compares finite models, not tail predictions for a live queue. For more extreme rates than the fixture, very small stationary probabilities may underflow.
