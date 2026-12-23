---
title: Structure
---

Pick: 2

Pool: First
Points each: 2
Pick: 5
1.  A member with points.
Points: 3
=   1
Text: A region in a pool.
Pool: Nested
End pool:
End pool:

2.  Same key.
Key: twice
=   1

3.  Same key again.
Key: twice
=   2

4.  A bad key.
Key: Not A Slug
=   3

Description: Too late.

Include: missing.question.md
Include: ../outside.question.md
Include: bank/notes.md
Include: bank/none-*.question.md
Include: bank/one.question.md#absent
Include: bank/broken.question.md

Pool: Empty
End pool:

Pool: Never closed
5.  Last.
=   1
