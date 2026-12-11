# Review and terminology

This optional companion page is not a transcription of the Wiley book's exercises, bibliography, glossary or index. It adds original questions and a small vocabulary to tie together the nine chapters.

## Review questions

**A log service compresses 960 bits down to 120 on average. The channel code maps groups of 12 compressed bits to 20 channel uses. What changed at each stage?** Compression removed an average of 840 description bits per record; the channel code added controlled redundancy, spending an average of about 200 uses per record if padding and framing are negligible. It would take additional modeling to turn that average into a latency guarantee.

**A binary channel erases each symbol independently with probability 0.2. Its unconstrained capacity is 0.8 bits/use. Can a rate-0.75 code have zero block error on every received word?** No. For every nonempty block there is a positive chance all symbols are erased, leaving multiple messages compatible with the output. The asymptotic theorem is about vanishing error below capacity, not zero error on every finite block.

**Two orthogonal real modes have noise powers 1 and 4. Allocate a total power of 2. Why might the optimum leave the noisier mode idle?** With only the first mode active its noise-plus-signal level is 3, below the second mode's noise-only level 4. Moving a small amount of power to that second mode therefore lowers the log-sum capacity to first order. The KKT check is the relevant certificate, not an equal-split rule.

**An equally likely bit may be reconstructed with Hamming distortion D = 1/4. Why is the lower bound not 3/4 bit per symbol?** Mutual information measures uncertainty, not fraction of exact reproductions. Here the rate is 1 − h₂(1/4), about 0.189 bits per source symbol in the asymptotic average-distortion model.

## Terms worth keeping separate

- **Capacity:** asymptotic bits per channel use under a defined input constraint.
- **Error exponent:** exponential rate of decrease in an error probability, not an error probability or an implementation cost.
- **Syndrome:** the vector of parity-check failures; it identifies an error class and is not generally a unique error pattern.
- **Rate–distortion function:** the minimum asymptotic description rate at a permitted expected distortion, under the specified source model and reproduction alphabet.
- **Bandwidth:** a frequency constraint; converting bits/use to bits/second requires a channel-use or waveform model.
