
## 2024-03-24 - Combinatorial Optimization: Hoisting Entity Extraction and Eliminating Heap Allocations
**Learning:** String processing and heap allocations in heavily nested hot loops are major bottlenecks in this architecture. `extract_entities` was needlessly repeatedly allocating and computing text splits inside the combinatorial opportunity checking loop (`for c1 in ... for c2 in ...`). Additionally, creating `Vec<Box<dyn DependencyPattern>>` every time caused heavy heap churn.
**Action:** Always extract invariant code like entity extraction ahead of nested loops when comparing large cross-products of options. Switch `Vec<Box<dyn Trait>>` to a stack-allocated array of trait references (`[&dyn Trait; N]`) to avoid heap overhead in combinatorial validation paths.
