---
title: Caches
---
Shuffle answers: true
Quiz description: Answer <b>every</b> question.

Title: Levels
1.  Which level is closest to the core?
...  Think about latency.
*a) L1
...  Right, L1 is per core.
b)  DRAM
+   Well done.
-   Look again.

2.  DRAM keeps its contents without power.
a)  True
*b) False

3.  Which are caches?
[*] L1D
[ ] TLB
[*] L2

4.  AMAT in ns?
=   6 +- 0.5

5.  Miss rate?
=   0.028695 sig 4

6.  How many cores?
=   [2, 8]

7.  Lines are [[64]] bytes, the policy is [[select: *LRU | FIFO]],
    the file is [[~2: config.py]] and the output [[contains: hits]].

8.  Why are larger lines slower to fill?
____
!   They take more bus cycles.

9.  Upload your patch.
^^^^

Title: Amdahl
10. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F [0, 1] 2
Var: n [1, 100] 0
Answers: 5 +- 1%

11. Match each level to its latency.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Distractor: 1 s

12. Classify each component.
Category: Hardware
    TLB
Category: Software
    Scheduler
Distractor: Coffee

13. Order from fastest to slowest.
Top label: Fastest
1)  L1
2)  DRAM

---
answer_points: {b: 0.5}
shuffle: false
---
14. Which is closest?
*a) L1
b)  L2

---
max_words: 100
spell_check: true
---
15. Explain [the cache](/courses/1/pages/caches).
____

---
shuffle: true
---
16. Match.
Match: a -> x
Match: b -> y

17. Exactly?
=   42
