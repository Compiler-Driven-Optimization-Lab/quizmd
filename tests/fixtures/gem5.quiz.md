---
title: Gem5 basics
published: false
due_at: "{{ .Vars.due }}"
---
Quiz description: Answer every question.

                  Show your work.

Shuffle answers: true

Title: Predictors
Points: 0.5
1.  Which predictor had the fewest mispredictions?
...   General feedback.
a)  `LocalBP()`
*b) `TAGE()`
...  TAGE is the best here.
c)  `BiModeBP()`
+   Well done.
-   Look at stats.txt.

2.  The sky is blue.
*a) True
b)  False

3.  Which are caches? ![diagram](file:diagram)
[*] L1D
[ ] TLB
[*] L2

4.  What is $\sqrt{2}$?
=   1.4142 +- 0.0001

5.  Miss rate?
=   0.028695 +- 10%

6.  How many cores?
=   [2, 8]

7.  Speedup to four significant digits?
=   1.345 sig 4

8.  Who maintains gem5?
*   The gem5 community
*   gem5 community

9.  Explain execute-in-execute.

    Use complete sentences.
____
!   Execution happens in the execute stage.

10. Upload your patch.
^^^^

11. The file is [[~3: src/cpu/o3/FuncUnitConfig.py]]; IntMul takes [[3]] cycles,
    IntDiv [[contains: 20]], and the tool is [[select: *build | cmake | scons]].
    Ignore `[[not a blank]]`.

Title: Amdahl
12. What is the speedup when F=`F` and n=`n`?
Formula: 1 / (1 - F + F / n)
Var: F [0, 1] 2
Var: n [1, 100] 0
Answers: 5 +- 1%
