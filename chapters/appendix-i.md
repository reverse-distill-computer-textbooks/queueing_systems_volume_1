# Appendix I. Using transforms to analyze queues

Transforms replace a distribution or sequence with a function that makes combinations and evolution easier to calculate. This note uses probability-generating functions in the positive-power convention and explicitly relates them to the engineering unilateral z-transform.

## §I.1 Why replace a sequence by a function?

Adding independent durations requires convolving their distributions. In an appropriate transform domain convolution becomes multiplication, often easier than directly calculating each possible departure time. Suppose a discrete two-stage service takes one slot with probability 3/4 or two slots with probability 1/4 per stage, independently. The PGF is `(3z/4 + z²/4)²`, so the probabilities of 2, 3, 4 slots are 9/16, 6/16, and 1/16. For dependent stages the same product can be wrong even if both marginals look right; preserve a shared phase or condition on it first.

**When to use it:** for independent increments or linear recurrences. For a single small table, direct convolution can instead be a useful independent check.

## §I.2 Discrete transforms and probability-generating series

For a count N, define `G(u)=E[uᴺ]`, so the probability of k is the coefficient of uᵏ. The unilateral engineering convention is `Z{x}[z]=Σₖ₌₀∞ x[k]z⁻ᵏ`, thus `Z{P(N=k)}[z]=G(1/z)` where the series converges. A geometric count with probabilities `P(N=k)=(1−r)rᵏ` has `G(u)=(1−r)/(1−ru)` on |ru|<1; with r=3/4 the first derivative at u=1 gives mean 3. Under the inverse-power convention the corresponding causal region is |z|>r. Declaring the convention makes the sign of a shift and the direction of convergence unambiguous.

**Common failure:** `G''(1)` is the second factorial moment, not E[N²]. Add `G'(1)` before subtracting the squared mean to get the variance.

## §I.3 Laplace transforms for nonnegative times

For a waiting time T use `L(s)=E[e⁻ˢᵀ]` for s≥0, extending elsewhere only where it converges. The formula applies to an atom at zero as well as a density. If T is immediate with probability 1/3 and otherwise exponential at rate 2/s, then `L(s)=1/3 + (2/3)·2/(2+s)`; as s grows, the expression tends to 1/3, exposing the no-wait mass. The derivative at zero gives mean 1/3 second via `E[T]=−L'(0+)` when the mean is finite. A time distribution and its survival curve have different Laplace transforms: integrating the survival curve gives `(1−L(s))/s` for s>0.

**When to use it:** when times are continuous or a service-time transform enters a generating function for a conditional Poisson count. Always check `L(0)=1` for a proper time distribution, and check that each term has compatible units.

## §I.4 Solving recurrences and differential equations

Unilateral transforms must account for initial conditions. If `y[n+1]=a y[n]+b[n]` with `y[0]=y₀`, then in a positive-power series `Y(u)=(y₀+uB(u))/(1−au)`. The u in the forcing term records the one-step delay. Similarly, Laplace transformation of `y'(t)+c y(t)=b` with `y(0)=0` yields `Y(s)=b/[s(s+c)]`, hence `y(t)=(b/c)(1−e⁻ᶜᵗ)` for c>0. The coefficient or time-domain solution is the quantity to interpret, not just the rational expression.

**Worked application:** transient occupancy of an M/M/1/1 system started empty satisfies `p₁'=λ(1−p₁)−μp₁`. The previous result gives `p₁(t)=λ/(λ+μ)·(1−e⁻⁽λ⁺μ⁾ᵗ)`. With λ=1 and μ=2 per second, the occupancy at t=1 s is about 0.3167, below equilibrium 1/3. The omitted initial-state term would matter if the buffer started full.

## Review Q&A

**Q:** Does `G(1)=1` prove that a proposed function is a PGF?  
**A:** No; the power-series coefficients must also be nonnegative and sum to one.

**Q:** Why does multiplying a queue transform by its own arrival transform sometimes fail?  
**A:** The state is usually constructed from earlier arrivals. Independence must be justified for the particular state and increment, or replaced by conditioning on enough information.
