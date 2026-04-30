## 2024-05-24 - Initial Run
**Learning:** Just starting, no insights yet.
**Action:** None.

## 2024-05-24 - Combinatorial Check Optimization
**Learning:** In combinatorial dependency analysis, repeatedly allocating `HashSet` and dynamic trait vectors (`Vec<Box<dyn DependencyPattern>>`) inside nested loops (O(N*M)) severely degrades performance.
**Action:** Always hoist entity extraction and set intersections outside of condition loops. Use stack-allocated arrays `[&dyn Trait; N]` instead of heap-allocated `Vec<Box<dyn Trait>>` for polymorphic behavior in hot paths.
