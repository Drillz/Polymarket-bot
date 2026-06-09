## 2024-06-09 - Combinatorial Opportunity Pre-filtering
**Learning:** Checking combinatorial pair sets can be bottlenecked by redundant string operations inside the n^2 condition loop. `analyze_dependency` extracts and intersects entities on every single iteration of the O(N*M) loop.
**Action:** Extract entity calculation to occur once per market pair, pre-calculate the shared entities, and pass it down via an internal helper method `analyze_dependency_with_shared`.
