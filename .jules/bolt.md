## 2024-05-18 - Combinatorial Arbitrage Loop Memory Allocations
**Learning:** In `check_combinatorial_pair`, O(N*M) dynamic allocations occurred due to redundant `HashSet` creation for shared entities, and heap allocating `Vec<Box<dyn DependencyPattern>>` within the hot inner loop `analyze_dependency`.
**Action:** Hoist entity extraction and intersection outside nested loops. Replace `Vec<Box<dyn Trait>>` with a stack-allocated array `[&dyn Trait; N]`.
