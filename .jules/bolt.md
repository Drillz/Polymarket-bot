## 2024-06-21 - Optimize Hash Map lookups and nested allocations

**Learning:** When checking combinatorial combinations of elements, taking O(N) heap allocations within a hot path leads to significant overhead. Furthermore, repeated entity parsing strings per inner loop and redundant hashing and set creations dramatically impacts performance. Using static stack arrays and extracting computations out of the innermost loops can double performance.

**Action:** Pre-calculate entities out of loop, share by reference during calculations to `analyze_dependency_with_shared`, and avoid unnecessary `.clone()` and map operations over `String` ids in `find_combinatorial_opportunities`.
