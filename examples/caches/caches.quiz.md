---
title: "Quiz 3: Caches ({{ term }})"
shuffle_answers: true
default_points: 1
canvas:
  due_at: "{{ due }}"
  published: false
---

Description: Answer **every** question. You have one attempt.

1.  Which level of the hierarchy is closest to the core?
*a) L1
Feedback: Right, each core has its own L1.
b)  L2
c)  DRAM
General feedback: Think about latency.

2.  DRAM keeps its contents without power.
True or false: false

3.  Which of these are caches?
Points: 2
[x] L1D
[ ] The scheduler
[x] The TLB

4.  A line is [[64 | sixty-four]] bytes, and the usual
    replacement policy is [[select: *LRU | FIFO | random]].
Points: 2

<!-- A comment: never shown to students. -->

Text: Questions 5 and 6 use this loop:

    ```c
    for (int i = 0; i < n; i++)
        sum += a[i];
    ```
Title: The trace

5.  With 4-byte integers and 64-byte lines, one miss is followed by how many hits?
=   15

6.  What is the speedup when a fraction `F` of the work runs on `n` cores?
Formula: 1 / (1 - F + F / n)
Var: F from 0.1 to 0.9, 2 decimals
Var: n from 2 to 16
Tolerance: 1%

7.  Match each level to its latency.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Distractor: 1 s

Pool: Cache arithmetic
Pick: 1
Points each: 3
Include: bank/amat.question.md
End pool:

8.  Explain write-back caching.
Points: 4
Essay:
Max words: 300
Grader notes: Look for the dirty bit and deferred writes.
