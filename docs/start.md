# Start here

Original companion to George J. Klir and Bo Yuan’s 1995 first edition. Membership grades describe the degree to which a value matches a concept. They are not automatically probabilities.

![Two membership functions with an alpha threshold](../diagrams/cuts.svg)

## Reading path

Chapters 1–9 cover the theory, from cuts and operations through relation equations and uncertainty. Chapters 10–17 move into construction, reasoning and applications. Start with [graded membership](01.md), then [choose aggregation](03.md) and [solve for an unknown grade vector](06.md).

## Relation equation lab

A finite max–min relation equation is not a linear system over real numbers. The lab computes a residual upper bound and checks whether it reaches every target exactly. A finite threshold oracle checks the results independently.

- [Python implementation](../labs/max_min_relation.py)
- [Rust implementation](../labs/max_min_relation.rs)
- [Run instructions and test scope](../labs/README.md)
