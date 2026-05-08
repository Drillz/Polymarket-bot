## 2024-05-08 - Hoisting redundant intersection of entities
**Learning:** Checking combinatorial opportunities in O(N*M) can be slow if we perform the expensive operation of extracting and intersecting string sets (via `HashSet`) inside nested condition loops.
**Action:** Always extract shared invariant data (like market metadata sets) before hot loops over condition combinations, and pass a reference to avoid overhead.
