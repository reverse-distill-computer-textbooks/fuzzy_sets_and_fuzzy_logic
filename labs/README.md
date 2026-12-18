# Solve a max–min relation equation

For a finite fuzzy relation matrix (A), solve the equation `b[i] = max_j min(A[i,j], x[j])`. The labels `0, 1, 2` denote grades (0, 1/2, 1), not probabilities. Max and min use order only, so the lab needs no floating-point tolerance.

First solve the weaker inequalities `A ∘ x ≤ b`. If `A[i,j] ≤ b[i]`, the entry imposes no bound on `x[j]`. Otherwise `x[j] ≤ b[i]` is necessary and sufficient for the entry. Take the tightest bound in each column. The resulting vector is the greatest vector satisfying the inequalities. If even it falls below some target, no smaller vector can reach that target, by monotonicity. If it reaches every target, it is the greatest exact solution, not necessarily the only one.

For rows `[2, 1, 0]` and `[0, 2, 1]` and target `[1, 2]`, the greatest solution is `[1, 2, 2]`; `[0, 2, 0]` is another solution. If the first row instead starts with 1 and its target is 2, all entries in that row are too small, so the equation is infeasible.

From the repository root:

```sh
python3 labs/max_min_relation.py
rustc --edition=2021 -D warnings labs/max_min_relation.rs -o /tmp/max_min_relation
/tmp/max_min_relation
```

Both implementations test all 6,561 two-by-three systems on the three-grade lattice. The oracle tests all 27 candidate vectors for each system, using Boolean threshold cuts rather than residuation or the implementation’s numerical composition routine. It checks both feasibility and componentwise dominance of the returned solution over every exact candidate.
