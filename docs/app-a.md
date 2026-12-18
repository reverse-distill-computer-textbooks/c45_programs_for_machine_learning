# Appendix · Reading or writing a tree learner

The print appendix documents the historical implementation. This companion gives an independent way to read such a system. It does not reproduce its source or promise bit-for-bit compatibility.

## Make a file map

Identify the schema reader, example reader, statistics collector, split scorer, tree builder, simplifier and predictor. Sketch their inputs and outputs on a single page. In particular, find where missing values first become a distinct representation; postponing that decision until prediction can hide errors made at training time.

## Name what a node stores

A fresh educational tree can use two variants: a leaf holding its class totals, or a decision holding a predicate and child references. Keep branch weights separate from child reference identity. Write down the units of each count. When an unknown measurement sends half the weight down each branch, no child's contribution should be counted as a full example.

## Build from a fresh specification

Begin with a three-row dataset and an exhaustive hand calculation of candidate scores. Test pure nodes, repeated values, zero split information and an unknown observation. Add one behavior at a time and check it against a reference calculation rather than reproducing the original program's arrangement or source.

## Find behavior by following a case

When predictions disagree, trace one observation from the parser to the returned scores. Compare field interpretation, threshold equality, child order and tie rules. Record the first point of disagreement. A small example reaching a single boundary can diagnose more than a large batch's aggregate accuracy.
