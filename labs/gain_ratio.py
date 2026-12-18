import math
import sys


def entropy(counts):
    total = sum(counts)
    return -sum(p * math.log2(p) for n in counts if n for p in [n / total])


def score(a, b, unknown):
    """Rows a and b list counts for classes 0 and 1."""
    na, nb = sum(a), sum(b)
    k = na + nb
    if not na or not nb:
        return 0.0
    gain = entropy([a[0] + b[0], a[1] + b[1]])
    gain -= (na * entropy(a) + nb * entropy(b)) / k
    return gain * k / (k + unknown) / entropy([na, nb, unknown])


def oracle(a, b, u):
    # Mutual information from individual contingency cells, in count units.
    rows = [sum(a), sum(b)]
    k = sum(rows)
    n = k + u
    mi = sum(x * math.log2(x * k / (rows[i] * (a[j] + b[j])))
             for i, row in enumerate([a, b]) for j, x in enumerate(row) if x)
    return mi / sum(x * math.log2(n / x) for x in rows + [u] if x)


if __name__ == "__main__":
    if "--test" in sys.argv:
        from itertools import product
        cases = 0
        for i, j, k, l, u in product(range(5), repeat=5):
            a, b = (i, j), (k, l)
            got = score(a, b, u)
            want = oracle(a, b, u) if i + j and k + l else 0
            assert abs(got - want) < 1e-12
            cases += 1
        print(f"passed {cases} contingency comparisons")
    else:
        for u in [0, 4, 12]:
            print(f"unknown={u} ratio={score((5, 1), (1, 3), u):.6f}")
