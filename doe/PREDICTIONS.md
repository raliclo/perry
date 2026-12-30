# react-1230: factors and predictions, written before the first run

Compile-time switches, `PERRY_DOE=constkey,colour,seqbirth` (none by default). Upper bounds were measured on an M6 with an unchanged compiler of main 0b50fa1a043 and hand-edited sources; instructions.

| Factor | What it does | Predicted |
|---|---|---|
| `constkey` | a class member keyed by a constant string of its statement list is the member that string names | fiber -40 %, every other program 0 |
| `colour` | the census that gives keys their slot reads chained stores (`this.a = this.b = v`) and comma statements in evaluation order | react stream -21 %, react switch -16 %, chained copy -59 %, ssr 0 |
| `seqbirth` | a constructor written as one comma statement has a birth layout | comma new -80 %, others 0; comma copy only together with `colour` |

A factor stays when one of its target programs has at least 5 % fewer instructions on both architectures, no program has more than 0.5 % more, and every arm prints what Node prints.
