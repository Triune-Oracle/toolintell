# FRI Concrete Parameter Metrics Example
## Classification: ARCHIVE

This reference configuration specifies the parameter sets necessary to achieve an 80-bit target security level over an extension field architecture:

| Parameter Metric | Target Asset Configuration |
| :--- | :--- |
| **Domain Size (Log Degree)** | $2^{20}$ (1,048,576 coefficients) |
| **Blowup Factor ($\rho^{-1}$)** | $4\times$ |
| **Evaluation Domain Size** | $2^{22}$ points |
| **FRI Folding Factor (Arity)** | 4 (2 bits reduced per layer step) |
| **Number of Query Rounds ($k$)** | 40 |
| **Extension Field Setup** | $\mathbb{F}_{p^4}$ (using Baby Bear as base) |

### Invariant Note
Reducing query counts beneath 32 requires a compensatory increase in the blowup factor to $8\times$ or $16\times$ to avoid widening the soundness gap bounds verified inside the mutation fuzzer.
