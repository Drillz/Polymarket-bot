## 2024-11-20 - Initialization
## 2024-11-20 - O(N*M) Allocation Avoidance
**Learning:** In Combinatorial Checks, hoisting string/entity processing outside the nested condition loops, and pre-computing sets for condition comparisons drastically speeds up evaluation (by reducing expensive inner-loop HashMap/HashSet creations).
**Action:** When finding optimization opportunities, look for any  allocations that are in inner loops, but evaluate properties invariant to the inner loop. Similarly check for heap allocations ( vs ).
