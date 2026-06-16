
## 2024-05-18 - Hoisting operations and avoiding allocations in hot paths
**Learning:** Found an O(N*M) performance bottleneck in `check_combinatorial_pair` where `HashSet` intersections and dynamic `Box` allocations inside `Vec<Box<dyn DependencyPattern>>` were repeatedly occurring within nested condition loops.
**Action:** Avoid allocating memory within hot loops. Compute expensive set intersections and string entity extractions once before the loops. Use stack-allocated arrays for polymorphic trait references (e.g. `[&dyn Trait; 5]`) instead of dynamically allocating traits inside heap structures.
