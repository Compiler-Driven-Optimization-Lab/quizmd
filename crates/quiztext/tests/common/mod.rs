//! The sample quizzes of the Go reference's tests.
#![allow(dead_code)]

/// `sample` of canvas-sync's internal/quiztext/quiztext_test.go.
pub const GEM5: &str = include_str!("../../../../tests/fixtures/gem5.quiz.md");

/// `arranged` of the same file.
pub const ARRANGED: &str = include_str!("../../../../tests/fixtures/arranged.quiz.md");

/// `scored` of the same file.
pub const SCORED: &str = include_str!("../../../../tests/fixtures/scored.quiz.md");

/// `sample` of canvas-sync's internal/qti/qti_test.go, every question type
/// the format has.
pub const EVERY_TYPE: &str = r#"---
title: Caches
---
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
"#;
