Quiz title: Markdown & "HTML" <edge> cases
Quiz description: Read *carefully*. Visit https://example.com/a?b=1&c=2 or <https://example.org>.

                  | Level | Latency |
                  |:------|--------:|
                  | L1    | 1 ns    |
                  | DRAM  | 100 ns  |

                  - [ ] a task
                  - [x] a done task

Title: A "quoted" title & more
1.  Consider this code:

    ```c
    for (int i = 0; i < n; i++) {
        a[i] = b[i] & 0xff;   // $not math$ [[not a blank]]
    }
    ```

    What does `a[i] & 0xff` keep? It's the "low" byte, isn't it?
    Cost is $5 or $10; math is $x < y$ and $a_1^2 + b_2$.
*a) The low **byte**
...  Yes: `0xff` is eight ones.
b)  The ~~high~~ top byte<br>of the word
c)  <span style="color: red">Nothing</span> &amp; nothing else
d)  A [link](page:bytes "with a title") and an image ![alt text](img/x.png)

2.  Lists:

    - one
    - two
      1. nested
      2. more

    > quoted text

    ---

    Line one  
    line two with a hard break, x &lt; y, and an é.
[*] first
[*] second <em>emphasised</em>
[ ] third

3.  The answer is [[regex: ^\s*(?:yes|y)\s*$]] and [[regex: \bword\b]] and [[  spaced  ]].

4.  Scientific?
Formula: sqrt(a) * 1000 + round(b) - min(a, b) + pi
Var: a [1, 50] 1
Var: b [-5, 5] 3
Answers: 3 sci

5.  Exact formula.
Formula: a ^ 2 / (b + 1)
Var: a [2, 9]
Var: b [1, 3] 0
Answers: 4

6.  Numbers.
=   1_000 +- 5%
=   -0.5 dp 1
=   1e3
=   [-1.5, 2.5]
=   12 +- 0

7.  Upload <b>here</b>.
^^^^ pdf, zip  docx
...  Any of the three types.

Title: A title that is long enough to wrap onto
  a second line
Points: 2.5
8.  Short.
*   Ada Lovelace
