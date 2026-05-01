## 2024-05-15 - [Initial]
**Learning:** Initializing journal.
**Action:** Ready to log.
## 2024-05-15 - [Optimize combinatorial checks]
**Learning:** Found combinatorial check O(N*M) allocations by not pre-extracting entities. Hoisting `extract_entities` logic out of nested conditions loops per market pair saves huge dynamic allocation overhead.
**Action:** Always precalculate and hoist invariants like sets, entities and hashes out of nested tight loops if they are only dependent on the outer loop variables.
