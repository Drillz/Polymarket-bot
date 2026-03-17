## 2024-05-24 - Combinatorial Optimization

**Learning:** `check_combinatorial_pair` is a hot path called for every price update across related markets. The entity extraction and set intersection (`extract_entities`) was happening inside the condition loop for every pair of conditions (via `analyze_dependency`), leading to redundant O(N) operations inside an O(C1 * C2) loop.
**Action:** Hoisted the entity extraction and set intersection logic to the top of `check_combinatorial_pair`, and passed the pre-computed `HashSet<Entity>` into a new `analyze_dependency_inner` function. This reduced execution time by roughly 50% for 10,000 iterations (from ~38ms to ~18ms) by preventing redundant entity parsing.
