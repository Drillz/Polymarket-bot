## 2024-06-28 - Hoisting allocations out of combinatorial loops
**Learning:** In `check_combinatorial_pair`, nested condition loops cause massive overhead if entity extraction, `HashSet` intersections, and `Vec<Box<dyn Pattern>>` allocations are done per condition pair.
**Action:** Always hoist entity extraction and use stack-allocated arrays of `&dyn Trait` references outside `O(N*M)` loops when evaluating combinatorial arbitrage conditions.
