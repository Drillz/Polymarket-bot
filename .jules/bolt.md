## 2024-05-31 - Combinatorial Array allocation inside nested loop
**Learning:** Checking combinatorial opportunities on O(N^2) iterations can be very expensive if it recreates HashSets inside a double loop.
**Action:** Lift static computations outside the double loop and reuse them inside it.
