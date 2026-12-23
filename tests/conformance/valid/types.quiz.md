---
title: Every question type
description: Answer **every** question.
shuffle_answers: true
default_points: 2
---

## Choices

1.  Which level is closest to the core?
Points: 3
Key: closest-level
Tags: caches, recall
*a) L1
Feedback: Right, L1 is per core.
b)  L2
c)  DRAM
General feedback: Think about latency.

2.  DRAM keeps its contents without power.
True or false: false
If correct: Yes, it is volatile.
If incorrect: DRAM needs refreshing.

3.  Which are caches?
[x] L1D
[ ] TLB
[x] L2
Scoring: all-or-nothing
Shuffle: false

## Written answers

4.  Who maintains gem5?
Answer: The gem5 community
Answer: gem5 community

5.  AMAT in ns?
=   6 +- 0.5
=   [5, 7]

6.  Lines are [[64 | sixty-four]] bytes and the policy is [[select: *LRU | FIFO]].

7.  Explain write-back caching.
Essay:
Max words: 300
Min words: 50
Word count: yes
Grader notes: Look for the dirty bit and deferred writes.
Solution: A write-back cache defers the write until eviction.

8.  Upload your patch.
Upload: pdf, .zip
Max files: 2

Text: Read the trace in the handout before answering the remaining questions.
Title: Trace
Key: trace

## Structured answers

9.  What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F from 0 to 1, 2 decimals
Var: n from 1 to 100
Variants: 5
Tolerance: 1%

10. Match each level to its latency.
Match: L1 -> 1 ns
Match: DRAM -> 100 ns
Distractor: 1 s
Scoring: partial

11. Classify each component.
Category: Hardware
Item: TLB
Item: L1 cache
Category: Software
Item: Scheduler
Distractor: Coffee

12. Order from fastest to slowest.
Order: L1 **cache**
Order: L2 cache
Order: DRAM
Top label: Fastest
Bottom label: Slowest
