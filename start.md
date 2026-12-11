# Information Theory and Reliable Communication

Why do compression and error correction do opposite things to redundancy, yet belong in the same design? Compression removes predictable structure; channel coding adds controlled structure that makes noisy outputs distinguishable. Two rates and two error criteria organize the details: source description rate versus fidelity, and channel rate versus reliability.

![A source encoder compresses, the channel encoder adds redundancy, and the decoder faces stochastic noise.](assets/link-chain.svg)

## Study map

1. **Chapters 1–3:** Write the random variables and their joint law before choosing any code. From that law, distinguish the information in one observation, entropy, average mutual information, and the cost of a discrete description.
2. **Chapters 4–6:** Separate capacity and converse bounds from achievable finite-length error rates. Read the random-code argument as an existence result, then look at structure and decoding cost in parity, cyclic, and convolutional constructions.
3. **Chapters 7–9:** Decide which constraint belongs in the model: a cost per channel use, a waveform power and bandwidth budget, or an expected source distortion. A bound under one constraint doesn't automatically survive changing the model.

A practical read-through: start with chapters 1 and 2; learn to set up the capacity and source coding objectives in chapters 3–4; run both labs while reading 5–6. Then compare the rate-distortion lower bound with the channel-capacity upper bound in chapter 9.

## Lab: channel capacity

On a finite memoryless channel, each row Wₓ is a probability law on outputs given input x. For input distribution p, the output law is q = Σₓ pₓWₓ. The achievable mutual information is I(p;W) = Σₓ pₓD(Wₓ‖q), where D is relative entropy in bits. Maximizing over p yields the capacity in bits per channel use.

**How can the algorithm know when to stop?** For any full-support-on-used-outputs reference q and input law u, expanding the logarithm gives:

```text
sum_x u[x] D(W[x] || q) = I(u;W) + D(sum_x u[x] W[x] || q).
```

Nonnegativity of the last term bounds every I(u;W) by maxₓ D(Wₓ‖q). With q induced by the current p, the lower bound is I(p;W), the upper bound this maximum. Blahut–Arimoto is a later computational tool used here alongside chapter 4, not attributed to the 1968 text. One update weights pₓ by 2^D(Wₓ‖q) and renormalizes. Moving mass toward inputs that separate well from q raises the objective in exact arithmetic. The lab stops on the gap or returns the last interval at the iteration cap; the interval is subject to floating-point error, not a formally rounded certificate. The teaching implementation targets ordinary-sized probability tables and not extreme subnormal entries.

Try the channel where input 0 always exits as 0 and input 1 exits as 0 with probability 0.25. Its capacity is about 0.558239 bits/use at P(X=1) ≈ 0.427826, not the uniform input. The symmetric, erasure, and asymmetric binary cases in the tests use closed-form entropy formulas as independent oracles.

- [Python capacity implementation](examples/capacity.py) and [Python tests](tests/test_capacity.py)
- [Rust capacity implementation and tests](examples/capacity.rs)

**Check yourself.** If all rows are identical, what is capacity? Zero. Every row equals the output law for any p, so every divergence and both bounds are zero.

## Lab: parity checking

An extended Hamming (8,4) code stores data at numbered positions 3, 5, 6, 7. Each of positions 1 through 7 contributes its binary position label to a syndrome when its bit is 1. The parity bits at 1, 2, 4 are chosen so that the bitwise XOR of these labels is zero; position 8 makes the whole word even weight.

With at most one flipped bit, the syndrome locates the flip at positions 1 through 7, or gives zero if only position 8 flipped. Adjusting for odd overall parity separates these from the no-error case. Two flips have even parity, but their distinct labels XOR to a nonzero syndrome (position 8 contributes zero), so the decoder reports detection without a payload. Three flips need not be detected: flipping positions 1, 2, 3 from the zero word yields syndrome zero and odd parity, which is indistinguishable by these checks from a one-bit flip at position 8. The decoder then returns a wrong but valid word.

- [Python parity implementation](examples/parity.py) and [Python tests](tests/test_parity.py)
- [Rust parity implementation and tests](examples/parity.rs)

**Check yourself.** Does a minimum distance of four allow arbitrary two-bit correction? No. Some received words are two steps away from two distinct codewords. The guarantee here is single-error correction and double-error detection, not double-error correction.

[Run instructions and edition sources](README.md) · [Review and terminology](chapters/review.md)
