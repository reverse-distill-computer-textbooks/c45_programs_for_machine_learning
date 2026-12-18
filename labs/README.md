# Gain ratio with unavailable attributes

A tile inspection dataset has two labels. A measured probe partitions its known rows into counts (5, 1) and (1, 3); another 0, 4, or 12 rows have no probe measurement. The raw improvement is the known-row class entropy minus the weighted class entropy of the known children. Multiply that improvement by the known fraction. Divide by the entropy of the two known child masses and the unknown mass, normalized by all rows. Unknowns are a bookkeeping bucket for split information, not an extra prediction branch.

The program scores a single binary split on unweighted observations. It does not implement candidate screening by gain, continuous thresholds, fractional routing, recursion, pruning, or the full C4.5 system. An empty known branch makes the candidate ineligible; the function uses zero as its sentinel.

Run from repository root:

```sh
python3 labs/gain_ratio.py
python3 labs/gain_ratio.py --test
rustc --edition=2021 -D warnings labs/gain_ratio.rs -o /tmp/gain_ratio
/tmp/gain_ratio
/tmp/gain_ratio --test
```

The exhaustive oracle compares against a separate mutual-information calculation directly from contingency cells. Each class count and the unknown mass ranges from zero through four: 3,125 cases, including degenerate splits.
