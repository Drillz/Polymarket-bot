## 2025-04-09 - Combinatorial Checks Performance
**Learning:** Hot loops that evaluate large permutations of conditions can suffer massively from redundant O(N*M) computations like subset intersections or dynamic allocations (e.g. `Vec<Box<dyn Pattern>>`).
**Action:** Always hoist invariant logic (like extracting entities or shared string intersections) outside of combinatorial `O(N*M)` nested loops. Replace small heap-allocated lists in loop bodies with stack-allocated arrays (e.g. `[&dyn DependencyPattern; 5]`) to prevent allocation overhead.
