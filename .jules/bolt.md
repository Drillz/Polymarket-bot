## 2024-05-18 - Combinatorial check optimization
**Learning:** Hoisting entity extraction out of nested condition loops and replacing heap-allocated Vec of traits with stack-allocated arrays of references provides a 60% performance improvement (from 41s down to 16.4s on 100k calls).
**Action:** Use fast path early returns whenever checking expensive relations (e.g. text similarity, intersections) across combinatorial iterations.
