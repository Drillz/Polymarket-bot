## 2024-05-19 - Combinatorial check allocation optimization
**Learning:** Checking combinatorial opportunities in nested loops creates massive overhead if entity extraction and shared entity set generation are done inside the inner loops (which is O(N*M) where N and M are the number of conditions).
**Action:** Always hoist invariant logic (like extracting entities from market titles and computing the intersection) out of nested condition loops, and provide internal helper functions that accept the pre-computed state to avoid redundant heap allocations.
