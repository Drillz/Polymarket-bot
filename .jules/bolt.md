## 2024-03-18 - Combinatorial Optimization
**Learning:** Checking condition arrays in `check_combinatorial_pair` computes expensive regexes and string manipulations (like `extract_entities`) O(N*M) times.
**Action:** Always hoist invariant derivations (like entities and initial shared string processing) outside nested loops, especially in `check_combinatorial_pair`. Also, convert dynamically allocated dependency arrays into stack allocations, removing `.box()` overhead.
