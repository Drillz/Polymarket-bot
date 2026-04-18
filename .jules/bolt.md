
## 2024-04-18 - Combinatorial Arbitrage Bottleneck
**Learning:** In the core arbitrage engine (`check_combinatorial_pair`), checking every condition combination (O(N*M)) incorrectly performed redundant string parsing (`extract_entities`) and dynamic `Vec` allocations for dependency patterns.
**Action:** Always hoist invariant processing (like entity extraction and set intersection for two markets) out of O(N*M) condition loops, and use stack-allocated arrays (`[&dyn Pattern; 5]`) for fixed-size sets of trait objects to avoid heap allocation overhead in hot paths.
