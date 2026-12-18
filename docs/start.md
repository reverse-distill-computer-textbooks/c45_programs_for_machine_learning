# Start here

An independent companion to J. Ross Quinlan’s *C4.5: Programs for Machine Learning* (Morgan Kaufmann, 1993). It follows the [1993 printed contents](https://api.pageplace.de/preview/DT0400.9780080500584_A23596694/preview-9780080500584_A23596694.pdf#page=6). Read chapters 2–4 together to see why split scoring, absent observations and pruning are distinct design decisions.

## A classifier for a delayed sensor

A model that splits on a reading available for just one batch may look excellent on known values and be useless at dispatch time. Track evidence coverage separately from class purity; then check whether the learned branches still work on later batches.

![Known observations inform the split, and unknown observations reduce the evidence available](../assets/split-evidence.svg)

## Gain ratio lab

Compute the gain ratio of an original binary split as missing mass varies. The **known-value fraction** discounts the information gain; split information accounts for unknown mass explicitly. This is split scoring, not a complete tree learner or a drop-in reproduction of C4.5.

- [Python implementation](../labs/gain_ratio.py)
- [Rust implementation](../labs/gain_ratio.rs)
- [Lab instructions](../labs/README.md)
