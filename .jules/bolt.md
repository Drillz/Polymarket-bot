## 2024-05-18 - Hoist Entity Extraction in Arbitrage Engine
**Learning:** Checking combinatorial opportunities involves nested loops over conditions from two markets. Extracting entities inside the `analyze_dependency` function causes redundant `HashSet` allocations (O(N*M)) inside these hot loops.
**Action:** Extract entities and compute the shared intersection once per market pair, then pass the precomputed shared set into a new helper function `analyze_dependency_with_shared`. Also avoid allocating a new `Vec` of `Box`ed patterns in the loop by using an array of trait references.
