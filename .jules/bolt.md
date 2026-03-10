## 2024-05-23 - [Optimization] Hoist combinational nested loops in check_combinatorial_pair
**Learning:** Checking for combinatorial overlaps inside a nested pair evaluation (`m1.conditions.len() * m2.conditions.len()`) forces recurrent heap allocation string entity extractions and repetitive memory comparisons via Vec memory cloning.
**Action:** Lift static computations outside the combinatorial loops and pre-calculate intersecting relationships and utilize stack-allocated reference arrays instead of Vec. Doing this improved combinatorial execution latency drastically.
