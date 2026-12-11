# Appendix II. Probability foundations for queue analysis

A queue model has two separate layers: the sampling experiment that creates arrivals and service demands, and the state rule that combines them. Most modeling mistakes start by changing the sampling experiment without noticing.

## §II.1 Defining the experiment and conditioning

Choose the outcomes before computing probabilities. A useful distinction is conditioning on a random clock time versus conditioning on an arrival event. Suppose two operating regimes occupy equal fractions of clock time, one admitting arrivals at rate 1/s and one at rate 4/s. If rates are well-defined in each regime and finite boundary effects vanish, a uniformly sampled arrival belongs to the faster regime with fraction `4/(1+4)=0.8`, not 0.5. This reasoning counts events in proportion to intensity. For a homogeneous independent Poisson input, equality between arrival-seen and time-seen state fractions can hold under the no-anticipation conditions used for PASTA. Do not transfer that claim to arbitrary state-dependent or modulated arrivals.

**When to use it:** if telemetry asks what requests saw rather than what a dashboard saw. State both the conditioning event and the observation clock.

## §II.2 Distributions, mixed variables and variable changes

A cumulative distribution function `F(t)=P(T≤t)` handles discrete and continuous parts together. Take T=0 with probability 1/2 and exponential at rate 1/s otherwise. For t≥0, `F(t)=1−e⁻ᵗ/2` (time measured in seconds). The second half of the law is captured by a density on t>0; integrating only that density misses the atom at 0. Conditioning on T>0 yields a continuous exponential delay, a different variable from the original. Many waiting-time distributions have exactly this pattern: an idle server causes an atom at zero, while queued jobs sample a positive-delay law.

**When to use it:** report `P(T>t)` for an SLA, but distinguish “how often do we wait?” from “how long, given that we waited?”.

## §II.3 Expectations and conditioning on hidden structure

Linearity of expectation does not require independence. For correlated service S and interarrival A, the mean net input `E[S−A]` is the difference of means, but its variance requires the covariance term. Conditional expectations express the same calculation through a regime or phase. If a batch has E[B]=3 requests and each request succeeds independently with probability 0.8 conditional on B, then `E[successes]=E[E[successes|B]]=0.8·3=2.4`. Even if the successes within a batch become correlated, the mean still follows if every individual conditional success chance remains 0.8. The variance generally changes.

**When to use it:** choose the conditioning variable that simplifies the inner experiment, then state the law used to average it out.

## §II.4 Choosing among transforms, PGFs, and characteristic functions

A PGF tracks counts; a Laplace transform handles nonnegative durations; a characteristic function `E[eⁱᵘˣ]` exists for every real-valued X because the integrand has modulus one. A moment-generating function `E[eᵘˣ]` need not be finite in any positive neighborhood of zero. For a Poisson count at rate λ during an independent random duration S, conditioning first gives `E[zᴺ|S]=e^{−λ(1−z)S}`, and therefore the PGF is `L_S(λ(1−z))` for 0≤z≤1. If S is exponential at rate μ, this is `μ/[μ+λ(1−z)]`, a geometric count on 0,1,2,…, not generally Poisson.

**When to use it:** a transform identity is often cleaner than a derived probability table, but choose a domain where the transform actually exists.

## §II.5 Bounds and convergence are different promises

Markov's inequality gives `P(T≥t)≤E[T]/t` for nonnegative T and t>0. A mean of 2 ms implies at most 0.1 probability of at least 20 ms, too weak to certify a 1% SLA. Chebyshev can use finite variance; a central limit approximation requires conditions beyond knowing a mean and variance in queue traces. A law of large numbers justifies an appropriate long-run average under its assumptions, not an automatic Gaussian confidence interval for correlated waits. Independent replications or a justified regenerative method can make the correlation structure explicit.

**Q:** If service has finite mean but infinite second moment and λE[S]<1, must the FCFS M/G/1 have finite mean delay?  
**A:** No. Stability and finiteness of the mean wait are different properties; the infinite second moment can make the equilibrium mean wait infinite.

## §II.6 Random variables indexed by time

A process is a family of random variables, so marginals do not describe joint timing. Two binary activity traces can both show busy probability 1/2 at each time while one alternates and the other persists for long stretches. Their accumulated workloads have different tails. Stationarity refers to invariance of distributions under time shifts, whereas a Markov property asks whether the chosen present state is sufficient to predict the future. Observing only “queue nonempty” may hide how many jobs remain, turning a Markov state model into a non-Markov observable.

**Worked check:** with current occupancy fixed at one and non-exponential service, a job whose age is 10 s may be near completion or in a long-tail residual regime. If the conditional residual law depends on age, retaining only occupancy fails a Markov-state check. Retain age or an explicit service phase if appropriate.

## Review Q&A

**Q:** Can I infer independent interarrival gaps from a constant average arrival rate?  
**A:** No. Bursts interrupted by quiet periods can give the same rate as regularly spaced events or a Poisson process. Inspect interarrival and joint statistics.
