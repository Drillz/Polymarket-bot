## 2024-05-18 - Combinatorial Check Hoisting Optimization

**Learning:** When performing combinatorial dependency checks between two markets that have $M$ and $N$ conditions respectively, calculating shared entities inside the nested loop (e.g., $M \times N$ times) can create a massive performance bottleneck. The entity extraction uses string operations which are slow.

**Action:** Hoist the computation of shared entities (and title substring checks) *outside* the nested loop in `check_combinatorial_pair`. By doing this once per market pair instead of once per condition pair, we avoid redundant string operations. In benchmarks, this reduced the time taken by over 50%.
