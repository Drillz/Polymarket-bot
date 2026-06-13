## 2024-05-19 - Combinatorial Dependency Checks Optimization
**Learning:** Checking combinatorial dependencies in nested loops (`check_combinatorial_pair`) creates O(N*M) redundant allocations when using string intersections (`extract_entities`) and dynamically allocating `Vec<Box<dyn DependencyPattern>>` every time.
**Action:** Always extract shared computations (like entity extraction and set intersections) outside the loop tops, use early returns where possible, and prefer static array trait objects (e.g. `[&dyn DependencyPattern; N]`) to avoid heap allocations in hot paths.
