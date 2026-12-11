# Epilogue. From a solved queue to a useful model

This volume ends its progression from equilibrium birth–death queues to a reflected single-server workload. A practical lesson to take from that progression is to choose the smallest model that preserves the mechanism responsible for the question. The same system may need three distinct models for capacity planning, tail delay, and control.

**Worked comparison.** An arrival stream is Poisson with rate 0.75 jobs per second; each job takes one second on average. Both an M/M/1 and an M/D/1 approximation have utilization 0.75. Exponential service has second moment 2 s²; constant one-second service has second moment 1 s². In an FCFS M/G/1 queue the mean waiting time before service is λE[S²]/(2(1−ρ)). The two approximations predict 3 s and 1.5 s respectively, despite the same offered load and the same mean service time. Collect a service histogram, not just throughput, before choosing between them. At a finite buffer, explicitly count rejected jobs and do not assume a stable observation stream implies small waiting time under no drops.

**When to leave the equilibrium model.** A capacity figure is an equilibrium claim only if arrival and service conditions remain comparable across time. A short spike into an empty queue, a system still draining after a burst, and a high-utilization steady regime are different experiments. Start an event-driven simulation from a specified state, report the observation window and confidence intervals, and compare to a tractable special case before interpreting a more complicated run.

**Q:** A long-running mean agrees with a textbook formula. Does that justify reporting its predicted p99?  
**A:** No. Agreement of one moment does not verify the waiting-time distribution, nor does it rule out slowly varying rates or correlated service. Audit the inputs and measure the tail independently.
