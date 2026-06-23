## 2024-06-25 - Extracted shared entities in combinatorial checks
**Learning:** Checking nested O(N*M) combinations of market dependencies allocates new `HashSet`s for shared entities each time.
**Action:** Extract entity calculation and set intersection to the outer loop since they only depend on the markets (M1, M2), not individual conditions. Pass the shared entities down.
