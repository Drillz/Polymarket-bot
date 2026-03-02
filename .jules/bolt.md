## 2024-05-24 - Combinatorial Optimization
**Learning:** In combinatorial checking `check_combinatorial_pair`, repeated parsing of entities and allocations inside nested `O(N*M)` loops over `conditions` causes measurable overhead. Fast paths using `HashSet` overlap on the market's title can short-circuit combinatorial checking early.
**Action:** Always hoist entity parsing, structural overlaps, and allocations outside inner combinatoric loops when comparing elements like conditions across distinct markets. Use stack allocation where trait array sizes are known.
