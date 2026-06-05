## 2024-05-19 - Fast Path in Combinatorial Arbitrage Loop
**Learning:** Checking combinatorial loops over conditions is O(N * M). Often two markets have no shared entities and no subset relationships, which means none of the dependency patterns will match.
**Action:** Extract entity matching logic out of the `c1` x `c2` loop. Provide a fast-path early exit if the markets do not share entities or substrings, preventing redundant parsing and set intersections in hot inner loops.
