# Back matter. Finding symbols, formulas, and concepts

The original volume follows its two appendices with a notation guide (p. 396), a collection of important results (p. 400), and an index (p. 411). Use them in that order if a symbol-rich derivation has become hard to read. This orientation does not reprint any of those sections.

## Notation guide: record the convention before substituting

Write down the unit of every rate, whether the state counts customers in service and waiting, and whether a transform variable multiplies time or a discrete count. In particular, μ usually denotes a rate, not a mean duration. For c identical servers at μ jobs/s per server, `λ/(cμ)` and `λ/μ` answer different questions. Setup cost, blocking, and an arrival rate that depends on state require separate treatment.

## Formula collection: carry assumptions alongside results

Make a small card containing model, assumptions, output, and release criteria. Example: FCFS M/M/1, stable λ<μ, stationary queue, lifetime from arrival through service. At 4 jobs/s and μ=5 jobs/s, `E[T]=1/(μ−λ)=1 s` and Little’s law gives `L=4`. The 0.2 s mean service time is only one part of that result. This card does not apply to a finite-capacity loss experiment merely because its observed λ and μ happen to be the same.

## Index: search by the question you actually have

If terms fail, search for the measurement or object: residual life for inspection bias; an embedded chain for a chosen event clock; loss for a rejected arrival; or generating functions for a distribution of counts. Check the chapter number and the sampling point before bringing results into a new model.

**Q:** Why might a derivation use an arrival-epoch distribution when the report needs time-average occupancy?  
**A:** Event epochs can make the dynamics easier to solve. The resulting distribution still needs a justified bridge back to time averages; those are not interchangeable by notation alone.
