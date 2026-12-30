## Runners
- block-1-x64: AMD EPYC 7763 64-Core Processor, x86_64, 4 cores, 15 GiB, Linux Ubuntu 24.04.5 LTS
- block-2-x64: AMD EPYC 9V45 96-Core Processor, x86_64, 4 cores, 15 GiB, Linux Ubuntu 24.04.5 LTS
- block-3-x64: AMD EPYC 9V45 96-Core Processor, x86_64, 4 cores, 15 GiB, Linux Ubuntu 24.04.5 LTS
- block-4-mac: Apple M1 (Virtual), arm64, 3 cores, 7 GiB, Darwin 15.8.3
- block-5-mac: Apple M1 (Virtual), arm64, 3 cores, 7 GiB, Darwin 15.8.3
- count-m6: Apple M6, arm64, 12 cores, 32 GiB, Darwin 27.4
- count-x64: AMD EPYC 7763 64-Core Processor, x86_64, 4 cores, 15 GiB, Linux Ubuntu 24.04.5 LTS

## Output differs from Node or the program failed (not used)
- 10166/semantics-patched.js main: 'exit 1: TypeError: Cannot replace built-in member RegExp.prototype.exec: built-in objects are read-only in a compiled program (adding a new member is allowed)\n    at file:///Users/runner/work/perry/pe'
- 10166/semantics-patched.js nofacts: 'exit 1: TypeError: Cannot replace built-in member RegExp.prototype.exec: built-in objects are read-only in a compiled program (adding a new member is allowed)\n    at file:///Users/runner/work/perry/pe'

## Claims

| issue | claim | limit | x64 | arm64 | met |
|---|---|---:|---:|---:|---|
| 14978 | wall (default limit) | 1.25 | 0.451 [0.451-0.459] | 0.527 [0.505-0.549] | yes |
| 14978 | wall (default limit), facts off | 1.25 | 0.571 [0.561-0.601] | 0.731 [0.717-0.746] | yes |
| 14978 | build (default limit) | 1.25 | 0.237 [0.214-0.244] | 1.45 [1.39-1.52] | NO |
| 14978 | build (default limit), facts off | 1.25 | 0.268 [0.259-0.277] | 1.61 [1.51-1.71] | NO |
| 14978 | events (default limit) | 1.25 | 0.557 [0.545-0.57] | 0.386 [0.352-0.421] | yes |
| 14978 | events (default limit), facts off | 1.25 | 0.605 [0.595-0.61] | 0.465 [0.444-0.487] | yes |
| 14978 | derive_sets (default limit) | 1.25 | 1.23 [1.18-1.26] | 1.08 [1-1.16] | yes |
| 14978 | derive_sets (default limit), facts off | 1.25 | 2.77 [2.6-2.93] | 2.6 [2.36-2.84] | NO |
| 14976 | wall (default limit) | 1.25 | 1.12 [1.12-1.2] | 1.32 [1.32-1.32] | NO |
| 14976 | wall (default limit), facts off | 1.25 | 1.29 [1.25-1.37] | 1.55 [1.54-1.55] | NO |
| 14976 | read_dispatch (default limit) | 1.25 | 1.3 [1.26-1.36] | 1.36 [1.34-1.37] | NO |
| 14976 | read_dispatch (default limit), facts off | 1.25 | 1.64 [1.62-1.66] | 1.78 [1.73-1.83] | NO |
| 14976 | spread_reduce (default limit) | 1.25 | 0.986 [0.955-1.03] | 0.949 [0.94-0.958] | yes |
| 14976 | spread_reduce (default limit), facts off | 1.25 | 0.979 [0.945-1.11] | 0.977 [0.951-1] | yes |
| 14976 | enumerate (default limit) | 1.25 | 8.14 [7.67-8.43] | 6.78 [6.59-6.97] | NO |
| 14976 | enumerate (default limit), facts off | 1.25 | 7.74 [7.69-8.37] | 6.88 [6.79-6.96] | NO |
| 14977 | wall (default limit) | 1.25 | 1.79 [1.72-1.83] | 2.29 [2.11-2.46] | NO |
| 14977 | wall (default limit), facts off | 1.25 | 1.31 [1.27-1.33] | 1.62 [1.44-1.8] | NO |
| 14977 | build_live (default limit) | 1.25 | 0.929 [0.917-0.983] | 1.65 [1.55-1.75] | NO |
| 14977 | build_live (default limit), facts off | 1.25 | 0.893 [0.876-0.962] | 1.46 [1.37-1.55] | NO |
| 14977 | churn (default limit) | 1.25 | 3.49 [3.46-3.52] | 3.27 [2.95-3.6] | NO |
| 14977 | churn (default limit), facts off | 1.25 | 2.31 [2.26-2.35] | 2.03 [1.79-2.27] | NO |
| 14977 | facts do not make churn slower: facts on / facts off | 1.05 | 1.51 [1.5-1.53] | 1.62 [1.58-1.65] | NO |
| 14973 | HEAP=view wall (default limit) | 1.25 | 1.74 [1.74-2.1] | 2.22 [2.2-2.23] | NO |
| 14973 | HEAP=view wall (default limit), facts off | 1.25 | 1.86 [1.82-2.29] | 2.45 [2.4-2.49] | NO |
| 14973 | HEAP=view utf8_encode (default limit) | 1.25 | 3.91 [3.84-4.29] | 4.33 [4.22-4.43] | NO |
| 14973 | HEAP=view utf8_encode (default limit), facts off | 1.25 | 4.17 [3.99-4.68] | 5.03 [4.95-5.12] | NO |
| 14973 | HEAP=owned wall (default limit) | 1.25 | 1.57 [1.4-1.76] | 1.94 [1.93-1.96] | NO |
| 14973 | HEAP=owned wall (default limit), facts off | 1.25 | 1.65 [1.53-1.87] | 2.3 [2.29-2.31] | NO |
| 14973 | HEAP=owned utf8_encode (default limit) | 1.25 | 3.47 [3.06-3.57] | 3.86 [3.69-4.03] | NO |
| 14973 | HEAP=owned utf8_encode (default limit), facts off | 1.25 | 3.66 [3.33-3.75] | 4.64 [4.54-4.74] | NO |
| 10513 | any within 2x of typed | 2 | 1.23 [1.19-1.23] | 1.28 [1.27-1.3] | yes |
| 10513 | any within 2x of Node | 2 | 1.85 [1.81-2.17] | 1.77 [1.71-1.83] | yes |
| 10513 | any at most 35 instructions per element operation (152 per step) | 5,320 | 2,887 | 2,944 | yes |
| 10513 | am1 within 3x of Node | 3 | 2.43 [2.41-2.83] | 1.62 [1.57-1.68] | yes |
| 10496 | add8 within 3x of literal8 | 3 | 10.8 | 8.3 | NO |
| 10496 | method_add8 within 3x of literal8 | 3 | 26.2 | 17.2 | NO |
| 10496 | default_param_add at most 500 instructions | 500 | 509 | 681 | NO |
| 10511 | destructure within 2x of or0 | 2 | 1 | 1 | yes |
| 10511 | annotated within 2x of or0 | 2 | 1 | 1 | yes |
| 10511 | prop within 2x of or0 | 2 | 1.64 | 1.38 | yes |
| 10511 | destructure within 2x of Node | 2 | 0.693 [0.625-0.733] | 0.929 [0.895-0.963] | yes |
| 10511 | annotated within 2x of Node | 2 | 0.726 [0.638-0.756] | 0.919 [0.899-0.938] | yes |
| 10511 | prop within 2x of Node | 2 | 4.11 [4.04-4.18] | 3.96 [3.91-4.02] | NO |
| 10511 | bigmask within 2x of Node | 2 | 1.89 [1.82-1.95] | 2.67 [2.59-2.75] | NO |
| 10511 | no regression on node-forge, big.js, bignumber.js, decimal.js and nanoid (package suite, not run here) |  | not measured | not measured | open |
| 10505 | fnproto_any within 2x of fn_direct | 2 | 1 | 1 | yes |
| 10505 | fnproto_any at most 500 instructions | 500 | 6.5 | 9 | yes |
| 10505 | fn_call within 3x of fn_direct | 3 | 19.4 | 12.8 | NO |
| 10505 | push_any within 2x of push_typed | 2 | 3.33 | 3.47 | NO |
| 10527 | buffer within 1.5x of object | 1.5 | 19.7 [19.4-21.1] | 20.2 [19.9-20.5] | NO |
| 10527 | object within 3x of Node | 3 | 1.26 [1.18-1.27] | 1.38 [1.36-1.4] | yes |
| 10527 | mysql2's MockBuffer below 3 % of the CPU time (needs a MySQL server) |  | not measured | not measured | open |
| 10515 | u8 at most the instructions of u16 | 1 | 1 | 1.14 | NO |
| 10515 | buffer at most the instructions of u16 | 1 | 30.5 | 25.4 | NO |
| 10515 | u8 at most 150 instructions per element (32,768 per step) | 4,915,200 | 155,938 | 179,481 | yes |
| 10515 | u8any about equal to u16any | 1.25 | 1.38 | 1.44 | NO |
| 10515 | nanoid refill within 3x of Node | 3 | 14.2 [11-14.6] | 8.81 [8.47-9.16] | NO |
| 10501 | private within 2x of public | 2 | 6.36 | 6.82 | NO |
| 10501 | private at most 500 instructions | 500 | 140 | 150 | yes |
| 10501 | private_field_rw at most 200 instructions | 200 | 96 | 85 | yes |
| 10501 | private_method_call at most 300 instructions | 300 | 41 | 38.9 | yes |
| 10501 | lru-cache and redis below their 2026-09-26 cost (package suite, not run here) |  | not measured | not measured | open |
| 10495 | absent3 within 3x of own3 | 3 | 5.22 | 5.07 | NO |
| 10495 | literal_absent3 within 3x of own3 | 3 | 2.61 | 2.64 | yes |
| 10495 | proto_data3 at most 500 instructions | 500 | 1,099 | 992 | NO |
| 10495 | lru_get_opts within 5x of lru_plain | 5 | 7.45 | 8.73 | NO |
| 10495 | str_ctor_name at most 1,000 instructions | 1,000 | 704 | 655 | yes |
| 10509 | read_arguments within 2x of read_named | 2 | 12.7 | 13.3 | NO |
| 10509 | escape_arguments within 1.5x of escape_rest | 1.5 | 1.08 | 1.11 | yes |
| 10509 | no side-table entries for strict escaping objects; no regression in five packages (not run here) |  | not measured | not measured | open |
| 10871 | desc within 1.1x of plain | 1.1 | 0.615 | 1.08 | yes |
| 10871 | plain within 2x of Node | 2 | 1.01 [1-1.3] | 0.87 [0.852-0.888] | yes |
| 10871 | desc within 2x of Node | 2 | 0.911 [0.891-1.17] | 0.884 [0.86-0.909] | yes |
| 10871 | no regression on node-forge, commander, decimal.js and big.js (package suite, not run here) |  | not measured | not measured | open |
| 10166 | regex-test-literal n=100: the ratio to Node of the old engine | 4.8 | 3.08 [3.05-3.09] | 2.19 [2.11-2.27] | yes |
| 10166 | regex-test-literal n=1,000: the ratio to Node of the old engine | 5.1 | 3.12 [3.05-3.24] | 1.75 [1.72-1.77] | yes |
| 10166 | regex-test-literal n=10,000: the ratio to Node of the old engine | 5.3 | 3.39 [3.35-3.43] | 1.82 [1.79-1.85] | yes |
| 10166 | regex-test-literal n=100,000: the ratio to Node of the old engine | 5.5 | 3.46 [3.41-3.59] | 1.74 [1.71-1.78] | yes |
| 10166 | regex-test-literal n=1,000,000: the ratio to Node of the old engine | 5.4 | 3.55 [3.49-3.61] | 1.7 [1.66-1.75] | yes |
| 10166 | regex-test-literal-unicode n=100: the ratio to Node of the old engine | 4.8 | 3.27 [3.18-3.32] | 2.45 [2.31-2.59] | yes |
| 10166 | regex-test-literal-unicode n=1,000: the ratio to Node of the old engine | 5.5 | 3.37 [3.32-3.38] | 1.99 [1.94-2.03] | yes |
| 10166 | regex-test-literal-unicode n=10,000: the ratio to Node of the old engine | 5.3 | 3.51 [3.51-3.56] | 1.95 [1.92-1.98] | yes |
| 10166 | regex-test-literal-unicode n=100,000: the ratio to Node of the old engine | 5.4 | 3.67 [3.5-3.69] | 2.09 [1.91-2.26] | yes |
| 10166 | regex-test-literal-unicode n=1,000,000: the ratio to Node of the old engine | 5.5 | 3.64 [3.63-3.79] | 1.96 [1.96-1.97] | yes |
| 10166 | standalone, literal in the loop: the ratio to Node of the old engine | 1.47 | 1.76 [1.73-1.78] | 1.24 [1.05-1.42] | NO |
| 10166 | standalone, hoisted: the ratio to Node of the old engine | 2.63 | 4.67 [4.67-4.68] | 3.13 [2.98-3.28] | NO |
| 10166 | the literal form within 2x of the hoisted form (the issue says "a small constant") | 2 | 1.48 [1.37-1.5] | 1.36 [1.33-1.38] | yes |
| 10166 | semantics: lastIndex, subclass, own exec, conversion of the argument |  | equal | equal | yes |
| 10166 | semantics: a replaced RegExp.prototype.exec is seen |  | DIFFERS | DIFFERS | NO |
| 13139 | the program of the issue, 18 groups, user time of the process (default limit) | 1.25 | 4.76 [4.64-4.93] | 3.21 [3.07-3.34] | NO |
| 13139 | g0 (default limit) | 1.25 | 6.05 [5.89-6.05] | 5.78 [5.71-5.86] | NO |
| 13139 | g1 (default limit) | 1.25 | 16.4 [16-18] | 13.6 [13.5-13.7] | NO |
| 13139 | g18 (default limit) | 1.25 | 10.7 [9.43-11.2] | 8.56 [8.04-9.08] | NO |
| 17617 | uuid_v4 within 3x of Node (target of #10523) | 3 | 2.27 [2.18-2.3] | 1.72 [1.65-1.78] | yes |
| 17617 | read_only within 3x of Node (the same target, for the read alone) | 3 | 3.93 [3.7-4.13] | 4.44 [4.41-4.47] | NO |
| 17617 | hoisted within 2x of Node (target of #10523 for the call) | 2 | 3.14 [3.11-3.47] | 2.43 [2.39-2.47] | NO |
| 17617 | node_crypto within 2x of Node (target of #10523 for the call) | 2 | 2.01 [1.97-2.02] | 1.18 [1.15-1.2] | NO |
| 17663 | no parent, same module (default limit) | 1.25 | 0.792 [0.769-0.884] | 1.18 [1.13-1.22] | yes |
| 17663 | no parent, other module (default limit) | 1.25 | 1.34 [1.28-1.35] | 1.63 [1.59-1.66] | NO |
| 17663 | with parent, same module (default limit) | 1.25 | 0.789 [0.759-0.844] | 1.03 [1.02-1.05] | yes |
| 17663 | with parent, own modules (default limit) | 1.25 | 0.913 [0.88-0.931] | 1.15 [1.15-1.16] | yes |
| 17663 | no parent: other module as fast as the same module (1.25x) | 1.25 | 3.07 [2.93-3.25] | 2.86 [2.85-2.87] | NO |
| 17663 | with parent: own modules as fast as the same module (1.25x) | 1.25 | 1.21 [1.12-1.21] | 1.12 [1.1-1.13] | yes |
| 17663 | 1 levels: one file per class as fast as one file (1.25x) | 1.25 | 2.16 [1.95-2.26] | 1.95 [1.93-1.97] | NO |
| 17663 | 4 levels: one file per class as fast as one file (1.25x) | 1.25 | 3.05 [2.18-3.14] | 2.55 [2.38-2.71] | NO |
| 17663 | 8 levels: one file per class as fast as one file (1.25x) | 1.25 | 4.24 [2.55-4.3] | 3.65 [3.55-3.76] | NO |
| 17663 | 16 levels: one file per class as fast as one file (1.25x) | 1.25 | 4.65 [2.26-4.82] | 5.28 [5.09-5.47] | NO |
| 18821 | object literals after url: at most 3 % more instructions than without | 1.03 | 1.06 | 1.05 | NO |
| 18821 | object literals after params: at most 3 % more instructions than without | 1.03 | 1.07 | 1.04 | NO |
| 18821 | object literals after newparams: at most 3 % more instructions than without | 1.03 | 1.07 | 1.04 | NO |
| 18821 | object literals after headers: at most 3 % more instructions than without | 1.03 | 1.06 | 1.04 | NO |
| 18821 | class instances after params: at most 3 % more instructions than without | 1.03 | 1.47 | 1.37 | NO |

## Verdicts

- 10166: PARTLY: 12 of 15 claims met; NO: standalone, literal in the loop: the ratio to Node of the old engine; NO: standalone, hoisted: the ratio to Node of the old engine; NO: semantics: a replaced RegExp.prototype.exec is seen
- 10495: PARTLY: 2 of 5 claims met; NO: absent3 within 3x of own3; NO: proto_data3 at most 500 instructions; NO: lru_get_opts within 5x of lru_plain
- 10496: NOT: 0 of 3 claims met; NO: add8 within 3x of literal8; NO: method_add8 within 3x of literal8; NO: default_param_add at most 500 instructions
- 10501: PARTLY: 3 of 5 claims met; NO: private within 2x of public; open: lru-cache and redis below their 2026-09-26 cost (package suite, not run here)
- 10505: PARTLY: 2 of 4 claims met; NO: fn_call within 3x of fn_direct; NO: push_any within 2x of push_typed
- 10509: PARTLY: 1 of 3 claims met; NO: read_arguments within 2x of read_named; open: no side-table entries for strict escaping objects; no regression in five packages (not run here)
- 10511: PARTLY: 5 of 8 claims met; NO: prop within 2x of Node; NO: bigmask within 2x of Node; open: no regression on node-forge, big.js, bignumber.js, decimal.js and nanoid (package suite, not run here)
- 10513: SOLVED: 4 of 4 claims met
- 10515: PARTLY: 1 of 5 claims met; NO: u8 at most the instructions of u16; NO: buffer at most the instructions of u16; NO: u8any about equal to u16any; NO: nanoid refill within 3x of Node
- 10527: PARTLY: 1 of 3 claims met; NO: buffer within 1.5x of object; open: mysql2's MockBuffer below 3 % of the CPU time (needs a MySQL server)
- 10871: PARTLY: 3 of 4 claims met; open: no regression on node-forge, commander, decimal.js and big.js (package suite, not run here)
- 13139: NOT: 0 of 4 claims met; NO: the program of the issue, 18 groups, user time of the process (default limit); NO: g0 (default limit); NO: g1 (default limit); NO: g18 (default limit)
- 14973: NOT: 0 of 8 claims met; NO: HEAP=view wall (default limit); NO: HEAP=view wall (default limit), facts off; NO: HEAP=view utf8_encode (default limit); NO: HEAP=view utf8_encode (default limit), facts off; NO: HEAP=owned wall (default limit); NO: HEAP=owned wall (default limit), facts off; NO: HEAP=owned utf8_encode (default limit); NO: HEAP=owned utf8_encode (default limit), facts off
- 14976: PARTLY: 2 of 8 claims met; NO: wall (default limit); NO: wall (default limit), facts off; NO: read_dispatch (default limit); NO: read_dispatch (default limit), facts off; NO: enumerate (default limit); NO: enumerate (default limit), facts off
- 14977: NOT: 0 of 7 claims met; NO: wall (default limit); NO: wall (default limit), facts off; NO: build_live (default limit); NO: build_live (default limit), facts off; NO: churn (default limit); NO: churn (default limit), facts off; NO: facts do not make churn slower: facts on / facts off
- 14978: PARTLY: 5 of 8 claims met; NO: build (default limit); NO: build (default limit), facts off; NO: derive_sets (default limit), facts off
- 17617: PARTLY: 1 of 4 claims met; NO: read_only within 3x of Node (the same target, for the read alone); NO: hoisted within 2x of Node (target of #10523 for the call); NO: node_crypto within 2x of Node (target of #10523 for the call)
- 17663: PARTLY: 4 of 10 claims met; NO: no parent, other module (default limit); NO: no parent: other module as fast as the same module (1.25x); NO: 1 levels: one file per class as fast as one file (1.25x); NO: 4 levels: one file per class as fast as one file (1.25x); NO: 8 levels: one file per class as fast as one file (1.25x); NO: 16 levels: one file per class as fast as one file (1.25x)
- 18821: NOT: 0 of 5 claims met; NO: object literals after url: at most 3 % more instructions than without; NO: object literals after params: at most 3 % more instructions than without; NO: object literals after newparams: at most 3 % more instructions than without; NO: object literals after headers: at most 3 % more instructions than without; NO: class instances after params: at most 3 % more instructions than without

## Every case, x64: ms, median (minimum) on the first runner; then the ratio to Node of the medians, median over 3 runners

| case | Node | main | facts off | old v0.5.1665 | before 12-29 fixes |
|---|---:|---:|---:|---:|---:|
| 14978/bench.ts#build | 32 (25.5) | 7.8 (6.4) **0.24x** | 8.85 (7.7) **0.27x** |  |  |
| 14978/bench.ts#events | 205 (197) | 111 (106) **0.56x** | 124 (121) **0.61x** |  |  |
| 14978/bench.ts#derive_sets | 20.8 (19.5) | 26.3 (26.1) **1.23x** | 61 (60) **2.77x** |  |  |
| 14978/bench.ts#all | 258 (249) | 146 (140) **0.57x** | 195 (191) **0.73x** |  |  |
| 14978/bench.ts#wall | 333 (324) | 150 (145) **0.45x** | 200 (197) **0.57x** |  |  |
| 14978/bench.ts#user | 346 (336) | 134 (128) **0.39x** | 187 (181) **0.52x** |  |  |
| 14978/bench.ts#rss | 100,740 (100,340) | 52,476 (52,380) **0.52x** | 52,526 (52,484) **0.51x** |  |  |
| 14978/scaled.ts#build | 70.8 (62) | 41.1 (38.7) **0.51x** | 42.3 (39.8) **0.54x** |  |  |
| 14978/scaled.ts#events | 598 (560) | 224 (216) **0.39x** | 289 (280) **0.52x** |  |  |
| 14978/scaled.ts#derive_sets | 68.4 (65) | 112 (111) **1.57x** | 251 (250) **3.30x** |  |  |
| 14978/scaled.ts#all | 740 (698) | 377 (368) **0.51x** | 582 (576) **0.79x** |  |  |
| 14978/scaled.ts#wall | 818 (773) | 387 (376) **0.47x** | 589 (582) **0.72x** |  |  |
| 14978/scaled.ts#user | 801 (772) | 355 (341) **0.44x** | 526 (517) **0.66x** |  |  |
| 14978/scaled.ts#rss | 165,796 (137,748) | 135,788 (135,704) **0.82x** | 126,118 (126,092) **0.76x** |  |  |
| 14978/scaled.ts#growth | 2.65, 9.86 | 2.55, 8.37 | 2.93, 9.73 |  |  |
| 14976/bench.ts#read_dispatch | 177 (172) | 240 (234) **1.30x** | 289 (279) **1.64x** |  |  |
| 14976/bench.ts#spread_reduce | 97.3 (96) | 99.9 (99.1) **0.99x** | 108 (108) **0.98x** |  |  |
| 14976/bench.ts#enumerate | 12.1 (11.7) | 92.8 (91.8) **8.14x** | 93.7 (93.3) **7.74x** |  |  |
| 14976/bench.ts#all | 287 (281) | 433 (427) **1.50x** | 492 (481) **1.71x** |  |  |
| 14976/bench.ts#wall | 367 (359) | 442 (436) **1.12x** | 502 (490) **1.29x** |  |  |
| 14976/bench.ts#user | 375 (358) | 437 (430) **1.10x** | 497 (485) **1.23x** |  |  |
| 14976/bench.ts#rss | 80,040 (79,640) | 32,054 (31,836) **0.40x** | 32,202 (32,124) **0.41x** |  |  |
| 14976/scaled.ts#read_dispatch | 347 (341) | 470 (469) **1.36x** | 561 (556) **1.67x** |  |  |
| 14976/scaled.ts#spread_reduce | 188 (187) | 175 (174) **0.94x** | 204 (202) **0.91x** |  |  |
| 14976/scaled.ts#enumerate | 20.8 (19.7) | 185 (184) **8.96x** | 193 (192) **9.26x** |  |  |
| 14976/scaled.ts#all | 560 (549) | 833 (829) **1.53x** | 957 (953) **1.71x** |  |  |
| 14976/scaled.ts#wall | 641 (631) | 841 (838) **1.31x** | 967 (963) **1.46x** |  |  |
| 14976/scaled.ts#user | 647 (634) | 836 (833) **1.28x** | 962 (957) **1.43x** |  |  |
| 14976/scaled.ts#rss | 79,926 (79,556) | 32,066 (31,888) **0.40x** | 32,384 (32,216) **0.41x** |  |  |
| 14976/scaled.ts#growth | 2.05, 3.89 | 1.99, 3.94 | 1.96, 3.94 |  |  |
| 14977/bench.ts#build_live | 179 (164) | 176 (174) **0.93x** | 172 (168) **0.89x** |  |  |
| 14977/bench.ts#churn | 164 (161) | 569 (565) **3.49x** | 372 (370) **2.31x** |  |  |
| 14977/bench.ts#all | 345 (326) | 746 (741) **2.26x** | 545 (537) **1.63x** |  |  |
| 14977/bench.ts#wall | 446 (427) | 765 (759) **1.79x** | 566 (558) **1.31x** |  |  |
| 14977/bench.ts#user | 534 (504) | 714 (707) **1.45x** | 529 (516) **1.06x** |  |  |
| 14977/bench.ts#rss | 338,428 (336,668) | 244,004 (243,904) **0.72x** | 230,566 (230,472) **0.68x** |  |  |
| 14977/scaled.ts#build_live | 174 (164) | 180 (174) **0.90x** | 172 (167) **0.85x** |  |  |
| 14977/scaled.ts#churn | 420 (397) | 1,108 (1,097) **2.30x** | 799 (794) **1.60x** |  |  |
| 14977/scaled.ts#all | 592 (567) | 1,293 (1,272) **1.99x** | 973 (963) **1.43x** |  |  |
| 14977/scaled.ts#wall | 698 (674) | 1,314 (1,292) **1.76x** | 1,002 (992) **1.29x** |  |  |
| 14977/scaled.ts#user | 1,095 (1,048) | 1,251 (1,229) **1.20x** | 949 (932) **0.88x** |  |  |
| 14977/scaled.ts#rss | 382,328 (379,952) | 284,770 (284,612) **0.74x** | 286,968 (286,812) **0.75x** |  |  |
| 14977/scaled.ts#growth | 1.78, 2.85 | 1.68, 2.79 | 1.77, 3.24 |  |  |
| 14973/bench.ts:HEAP=view#utf8_encode | 64.1 (60.8) | 275 (272) **3.91x** | 300 (295) **4.17x** |  |  |
| 14973/bench.ts:HEAP=view#all | 64.1 (60.8) | 275 (272) **3.91x** | 300 (295) **4.17x** |  |  |
| 14973/bench.ts:HEAP=view#wall | 133 (129) | 278 (275) **1.74x** | 304 (299) **1.86x** |  |  |
| 14973/bench.ts:HEAP=view#user | 132 (121) | 275 (272) **1.82x** | 301 (297) **1.95x** |  |  |
| 14973/bench.ts:HEAP=view#rss | 74,752 (74,532) | 21,712 (20,476) **0.30x** | 21,712 (20,476) **0.29x** |  |  |
| 14973/bench.ts:HEAP=owned#utf8_encode | 70.4 (62.6) | 244 (242) **3.47x** | 258 (256) **3.66x** |  |  |
| 14973/bench.ts:HEAP=owned#all | 70.4 (62.6) | 244 (242) **3.47x** | 258 (256) **3.66x** |  |  |
| 14973/bench.ts:HEAP=owned#wall | 140 (131) | 247 (245) **1.57x** | 262 (260) **1.65x** |  |  |
| 14973/bench.ts:HEAP=owned#user | 141 (130) | 244 (243) **1.57x** | 260 (256) **1.67x** |  |  |
| 14973/bench.ts:HEAP=owned#rss | 74,806 (74,532) | 21,886 (20,740) **0.29x** | 21,712 (20,740) **0.29x** |  |  |
| 14973/scaled.ts#utf8_encode | 126 (119) | 561 (556) **4.07x** | 592 (588) **4.32x** |  |  |
| 14973/scaled.ts#all | 126 (119) | 561 (556) **4.07x** | 592 (588) **4.32x** |  |  |
| 14973/scaled.ts#wall | 196 (187) | 564 (559) **2.47x** | 597 (592) **2.65x** |  |  |
| 14973/scaled.ts#user | 192 (185) | 561 (556) **2.52x** | 593 (588) **2.70x** |  |  |
| 14973/scaled.ts#rss | 74,658 (74,532) | 21,886 (20,476) **0.29x** | 21,886 (20,476) **0.30x** |  |  |
| 14973/scaled.ts#growth | 2.06, 3.67 | 1.99, 3.95 | 1.99, 3.96 |  |  |
| 10513/bench.ts:any | 78.2 (75.6) | 170 (167) **1.85x** | 378 (377) **3.99x** |  |  |
| 10513/bench.ts:any#wall | 171 (160) | 210 (207) **1.07x** | 462 (461) **2.25x** |  |  |
| 10513/bench.ts:any#user | 168 (153) | 207 (204) **1.09x** | 460 (458) **2.32x** |  |  |
| 10513/bench.ts:any#rss | 73,950 (73,768) | 21,712 (20,740) **0.30x** | 21,712 (20,740) **0.30x** |  |  |
| 10513/bench.ts:any#growth | 1.84, 3.58 | 1.96, 3.92 | 1.99, 3.97 |  |  |
| 10513/bench.ts:typed | 77.2 (74.6) | 142 (141) **1.51x** | 147 (145) **1.54x** |  |  |
| 10513/bench.ts:typed#wall | 167 (162) | 177 (175) **0.87x** | 182 (179) **0.90x** |  |  |
| 10513/bench.ts:typed#user | 165 (160) | 174 (172) **0.91x** | 179 (177) **0.96x** |  |  |
| 10513/bench.ts:typed#rss | 73,926 (73,748) | 21,712 (18,660) **0.29x** | 21,712 (20,740) **0.29x** |  |  |
| 10513/bench.ts:typed#growth | 2.00, 3.76 | 1.97, 3.92 | 1.94, 3.88 |  |  |
| 10513/bench.ts:am1 | 436 (435) | 1,235 (1,234) **2.43x** | 1,635 (1,632) **3.00x** |  |  |
| 10513/bench.ts:am1#wall | 600 (596) | 1,498 (1,489) **2.14x** | 1,972 (1,967) **2.63x** |  |  |
| 10513/bench.ts:am1#user | 595 (590) | 1,496 (1,486) **2.19x** | 1,968 (1,965) **2.69x** |  |  |
| 10513/bench.ts:am1#rss | 74,528 (74,008) | 21,712 (20,476) **0.29x** | 21,712 (20,476) **0.29x** |  |  |
| 10513/bench.ts:am1#growth | 1.99, 3.99 | 2.00, 4.00 | 2.00, 3.99 |  |  |
| 10513/small.ts:any | 72.4 (71.4) | 88.8 (88.2) **0.87x** | 356 (356) **4.06x** |  |  |
| 10513/small.ts:any#wall | 164 (155) | 110 (109) **0.51x** | 439 (434) **2.28x** |  |  |
| 10513/small.ts:any#user | 157 (149) | 109 (107) **0.51x** | 436 (431) **2.36x** |  |  |
| 10513/small.ts:any#rss | 73,512 (73,368) | 21,886 (20,476) **0.30x** | 21,712 (18,660) **0.30x** |  |  |
| 10513/small.ts:any#growth | 1.84, 3.45 | 1.90, 3.76 | 1.99, 4.00 |  |  |
| 10513/untyped.ts:any | 41 (38) | 179 (179) **3.84x** | 182 (182) **3.99x** |  |  |
| 10513/untyped.ts:any#wall | 126 (117) | 229 (222) **1.56x** | 226 (224) **1.60x** |  |  |
| 10513/untyped.ts:any#user | 123 (111) | 225 (219) **1.63x** | 224 (219) **1.68x** |  |  |
| 10513/untyped.ts:any#rss | 74,368 (74,132) | 21,712 (20,740) **0.29x** | 21,712 (20,476) **0.29x** |  |  |
| 10513/untyped.ts:any#growth | 2.06, 4.00 | 1.96, 3.90 | 1.92, 3.81 |  |  |
| 10513/untyped.ts:am1 | 220 (218) | 629 (627) **2.40x** | 821 (819) **3.05x** |  |  |
| 10513/untyped.ts:am1#wall | 339 (335) | 767 (759) **1.92x** | 1,001 (991) **2.41x** |  |  |
| 10513/untyped.ts:am1#user | 332 (327) | 764 (756) **1.97x** | 997 (986) **2.48x** |  |  |
| 10513/untyped.ts:am1#rss | 75,108 (74,436) | 21,712 (20,740) **0.30x** | 21,712 (20,740) **0.29x** |  |  |
| 10513/untyped.ts:am1#growth | 1.98, 3.94 | 2.01, 4.00 | 1.99, 3.98 |  |  |
| 10496/bench.ts:literal8 | 22 (20.4) | 26.6 (25.2) **1.09x** | 38.2 (37.4) **1.60x** |  |  |
| 10496/bench.ts:literal8#wall | 113 (106) | 36 (34.5) **0.27x** | 50.8 (48.9) **0.38x** |  |  |
| 10496/bench.ts:literal8#user | 105 (98.1) | 32.9 (30.2) **0.28x** | 46 (39.4) **0.40x** |  |  |
| 10496/bench.ts:literal8#rss | 81,696 (81,564) | 28,568 (26,552) **0.30x** | 29,450 (26,812) **0.30x** |  |  |
| 10496/bench.ts:literal8#growth | 2.24, 4.17 | 1.67, 4.05 | 1.78, 3.30 |  |  |
| 10496/bench.ts:overwrite8 | 8.46 (8.35) | 34.7 (28.1) **3.10x** | 33.9 (32) **3.68x** |  |  |
| 10496/bench.ts:overwrite8#wall | 85.1 (82.2) | 47.1 (37.9) **0.40x** | 43 (41.1) **0.46x** |  |  |
| 10496/bench.ts:overwrite8#user | 75.6 (69.9) | 44.8 (34.7) **0.42x** | 40.7 (38.4) **0.48x** |  |  |
| 10496/bench.ts:overwrite8#rss | 73,512 (73,380) | 21,712 (20,476) **0.30x** | 21,712 (20,476) **0.30x** |  |  |
| 10496/bench.ts:overwrite8#growth | 1.91, 4.18 | 2.50, 3.89 | 1.93, 3.60 |  |  |
| 10496/bench.ts:add8 | 36.9 (31) | 197 (196) **5.05x** | 197 (196) **5.33x** |  |  |
| 10496/bench.ts:add8#wall | 128 (120) | 248 (242) **1.57x** | 249 (242) **1.75x** |  |  |
| 10496/bench.ts:add8#user | 117 (112) | 244 (238) **1.82x** | 245 (238) **1.89x** |  |  |
| 10496/bench.ts:add8#rss | 87,516 (87,076) | 24,344 (24,308) **0.28x** | 24,408 (24,408) **0.28x** |  |  |
| 10496/bench.ts:add8#growth | 1.70, 3.35 | 1.95, 3.89 | 1.93, 3.85 |  |  |
| 10496/bench.ts:method_add8 | 29.6 (23.6) | 447 (445) **15.54x** | 454 (452) **15.81x** |  |  |
| 10496/bench.ts:method_add8#wall | 123 (111) | 547 (544) **3.76x** | 564 (550) **3.83x** |  |  |
| 10496/bench.ts:method_add8#user | 113 (103) | 543 (539) **4.20x** | 559 (547) **4.29x** |  |  |
| 10496/bench.ts:method_add8#rss | 82,010 (81,832) | 25,252 (25,016) **0.31x** | 25,192 (25,188) **0.31x** |  |  |
| 10496/bench.ts:method_add8#growth | 1.57, 3.18 | 2.00, 4.00 | 1.98, 3.96 |  |  |
| 10496/bench.ts:default_param_add | 14.4 (13.4) | 655 (653) **42.64x** | 833 (829) **52.14x** |  |  |
| 10496/bench.ts:default_param_add#wall | 94.9 (92) | 796 (793) **6.89x** | 1,012 (1,007) **8.47x** |  |  |
| 10496/bench.ts:default_param_add#user | 85.5 (79.7) | 793 (789) **8.38x** | 1,007 (1,001) **10.32x** |  |  |
| 10496/bench.ts:default_param_add#rss | 74,996 (74,904) | 23,052 (22,924) **0.31x** | 23,414 (23,152) **0.31x** |  |  |
| 10496/bench.ts:default_param_add#growth | 2.26, 4.21 | 2.01, 4.00 | 2.00, 3.99 |  |  |
| 10496/bench.ts:merge_forin | 55 (50.9) | 126 (125) **2.30x** | 128 (128) **2.33x** |  |  |
| 10496/bench.ts:merge_forin#wall | 153 (140) | 163 (161) **0.98x** | 166 (165) **1.03x** |  |  |
| 10496/bench.ts:merge_forin#user | 147 (138) | 158 (155) **0.98x** | 161 (158) **1.01x** |  |  |
| 10496/bench.ts:merge_forin#rss | 77,972 (77,844) | 50,210 (50,084) **0.64x** | 50,404 (50,276) **0.65x** |  |  |
| 10496/bench.ts:merge_forin#growth | 2.42, 3.73 | 1.97, 3.78 | 1.64, 3.29 |  |  |
| 10496/escape.js:t1 | 44.3 (43.7) | 176 (175) **3.98x** | 181 (180) **4.21x** |  |  |
| 10496/escape.js:t1#wall | 86.8 (85.1) | 219 (217) **2.25x** | 226 (223) **2.36x** |  |  |
| 10496/escape.js:t1#user | 76.6 (70.9) | 215 (212) **2.54x** | 220 (219) **2.65x** |  |  |
| 10496/escape.js:t1#rss | 57,584 (57,332) | 24,190 (24,124) **0.42x** | 24,244 (24,240) **0.42x** |  |  |
| 10496/escape.js:t1#growth | 2.02, 4.00 | 2.02, 3.91 | 2.00, 3.93 |  |  |
| 10496/escape.js:t4 | 44.9 (43.5) | 393 (391) **8.71x** | 396 (395) **8.97x** |  |  |
| 10496/escape.js:t4#wall | 88.9 (85.3) | 483 (476) **4.84x** | 488 (483) **5.00x** |  |  |
| 10496/escape.js:t4#user | 80.6 (74.5) | 480 (473) **5.45x** | 485 (478) **5.54x** |  |  |
| 10496/escape.js:t4#rss | 57,594 (57,460) | 24,116 (23,992) **0.42x** | 24,242 (24,236) **0.42x** |  |  |
| 10496/escape.js:t4#growth | 2.00, 3.98 | 2.00, 4.02 | 2.00, 3.99 |  |  |
| 10511/bench.ts:destructure | 41.8 (39.8) | 26.1 (25.4) **0.69x** | 269 (269) **7.00x** |  |  |
| 10511/bench.ts:destructure#wall | 122 (119) | 35.2 (33.5) **0.31x** | 327 (326) **2.78x** |  |  |
| 10511/bench.ts:destructure#user | 116 (110) | 32.9 (30.6) **0.31x** | 323 (322) **2.97x** |  |  |
| 10511/bench.ts:destructure#rss | 73,236 (73,016) | 21,712 (20,476) **0.30x** | 21,712 (20,740) **0.30x** |  |  |
| 10511/bench.ts:destructure#growth | 1.98, 4.09 | 2.10, 4.22 | 1.99, 3.98 |  |  |
| 10511/bench.ts:annotated | 42.4 (40.7) | 27.1 (26.7) **0.73x** | 269 (269) **7.47x** |  |  |
| 10511/bench.ts:annotated#wall | 122 (119) | 35.9 (35) **0.32x** | 327 (326) **2.91x** |  |  |
| 10511/bench.ts:annotated#user | 114 (107) | 34.2 (32.6) **0.33x** | 324 (322) **3.20x** |  |  |
| 10511/bench.ts:annotated#rss | 73,262 (72,988) | 21,712 (20,476) **0.30x** | 21,886 (20,740) **0.30x** |  |  |
| 10511/bench.ts:annotated#growth | 2.04, 3.99 | 2.09, 4.20 | 1.99, 3.98 |  |  |
| 10511/bench.ts:or0 | 43 (41.3) | 25.9 (25.5) **0.72x** | 28.9 (26.9) **0.77x** |  |  |
| 10511/bench.ts:or0#wall | 124 (120) | 35.2 (33.6) **0.32x** | 37.6 (35.7) **0.33x** |  |  |
| 10511/bench.ts:or0#user | 121 (114) | 33 (31.3) **0.32x** | 35.2 (32.5) **0.32x** |  |  |
| 10511/bench.ts:or0#rss | 73,236 (73,000) | 21,886 (20,476) **0.30x** | 21,712 (20,124) **0.30x** |  |  |
| 10511/bench.ts:or0#growth | 1.90, 3.85 | 2.06, 4.06 | 2.04, 3.97 |  |  |
| 10511/bench.ts:prop | 25.5 (25.2) | 107 (106) **4.11x** | 447 (447) **17.76x** |  |  |
| 10511/bench.ts:prop#wall | 106 (102) | 132 (131) **1.24x** | 541 (540) **5.21x** |  |  |
| 10511/bench.ts:prop#user | 97.5 (94.9) | 129 (128) **1.33x** | 537 (537) **5.74x** |  |  |
| 10511/bench.ts:prop#rss | 73,256 (73,000) | 21,712 (20,740) **0.30x** | 21,712 (20,476) **0.30x** |  |  |
| 10511/bench.ts:prop#growth | 2.01, 4.05 | 2.00, 3.98 | 2.00, 3.99 |  |  |
| 10511/bench.ts:bigmask | 89.1 (88.6) | 162 (162) **1.89x** | 277 (275) **2.55x** |  |  |
| 10511/bench.ts:bigmask#wall | 183 (180) | 200 (200) **1.14x** | 340 (338) **1.54x** |  |  |
| 10511/bench.ts:bigmask#user | 173 (165) | 198 (196) **1.24x** | 338 (335) **1.67x** |  |  |
| 10511/bench.ts:bigmask#rss | 74,148 (74,012) | 21,886 (20,740) **0.30x** | 21,712 (20,740) **0.29x** |  |  |
| 10511/bench.ts:bigmask#growth | 1.96, 3.93 | 1.99, 3.97 | 1.99, 3.96 |  |  |
| 10511/bench.ts:bigarith | 308 (308) | 177 (177) **0.60x** | 270 (268) **0.65x** |  |  |
| 10511/bench.ts:bigarith#wall | 448 (444) | 217 (216) **0.51x** | 332 (329) **0.57x** |  |  |
| 10511/bench.ts:bigarith#user | 441 (432) | 215 (213) **0.52x** | 329 (326) **0.58x** |  |  |
| 10511/bench.ts:bigarith#rss | 74,474 (74,404) | 21,712 (20,124) **0.29x** | 21,712 (20,740) **0.30x** |  |  |
| 10511/bench.ts:bigarith#growth | 1.99, 3.97 | 1.98, 3.96 | 1.99, 3.97 |  |  |
| 10511/untyped.ts:prop | 12.5 (12.5) | 172 (172) **13.76x** | 226 (226) **18.07x** |  |  |
| 10511/untyped.ts:prop#wall | 88 (85) | 211 (210) **2.39x** | 275 (274) **3.14x** |  |  |
| 10511/untyped.ts:prop#user | 79.6 (77.3) | 208 (206) **2.82x** | 271 (270) **3.75x** |  |  |
| 10511/untyped.ts:prop#rss | 73,746 (73,628) | 21,886 (20,740) **0.30x** | 21,712 (19,812) **0.29x** |  |  |
| 10511/untyped.ts:prop#growth | 1.98, 3.98 | 1.98, 3.95 | 1.98, 3.93 |  |  |
| 10511/untyped.ts:bigmask | 45.5 (44.1) | 150 (147) **3.01x** | 182 (181) **3.55x** |  |  |
| 10511/untyped.ts:bigmask#wall | 132 (128) | 187 (183) **1.28x** | 226 (224) **1.54x** |  |  |
| 10511/untyped.ts:bigmask#user | 122 (116) | 185 (179) **1.43x** | 223 (219) **1.73x** |  |  |
| 10511/untyped.ts:bigmask#rss | 74,526 (73,740) | 21,712 (20,476) **0.29x** | 21,712 (20,476) **0.29x** |  |  |
| 10511/untyped.ts:bigmask#growth | 2.00, 4.00 | 1.96, 3.87 | 1.94, 3.85 |  |  |
| 10505/dyn.ts:fnproto_any | 77.1 (76.8) | 38.2 (38) **0.51x** | 552 (551) **6.71x** |  |  |
| 10505/dyn.ts:fnproto_any#wall | 168 (164) | 49.5 (49.1) **0.30x** | 674 (670) **3.66x** |  |  |
| 10505/dyn.ts:fnproto_any#user | 159 (151) | 47.1 (45.6) **0.30x** | 670 (668) **4.05x** |  |  |
| 10505/dyn.ts:fnproto_any#rss | 74,074 (73,892) | 21,712 (20,476) **0.30x** | 21,712 (20,740) **0.30x** |  |  |
| 10505/dyn.ts:fnproto_any#growth | 2.03, 4.02 | 2.00, 3.97 | 1.98, 3.96 |  |  |
| 10505/dyn.ts:fn_direct | 77 (76.2) | 38.2 (37.9) **0.54x** | 151 (150) **1.96x** |  |  |
| 10505/dyn.ts:fn_direct#wall | 167 (165) | 49.2 (49.1) **0.31x** | 192 (187) **1.11x** |  |  |
| 10505/dyn.ts:fn_direct#user | 161 (153) | 47 (45.9) **0.31x** | 189 (184) **1.18x** |  |  |
| 10505/dyn.ts:fn_direct#rss | 74,152 (73,984) | 21,886 (20,740) **0.30x** | 21,712 (20,740) **0.29x** |  |  |
| 10505/dyn.ts:fn_direct#growth | 2.00, 4.00 | 1.99, 3.97 | 1.94, 3.83 |  |  |
| 10505/dyn.ts:hasown_call | 86.8 (85.5) | 73.5 (71.8) **1.02x** | 192 (191) **2.47x** |  |  |
| 10505/dyn.ts:hasown_call#wall | 174 (169) | 99.5 (90.9) **0.57x** | 240 (237) **1.38x** |  |  |
| 10505/dyn.ts:hasown_call#user | 167 (161) | 96.7 (87.6) **0.58x** | 236 (233) **1.42x** |  |  |
| 10505/dyn.ts:hasown_call#rss | 73,068 (72,868) | 21,886 (20,476) **0.30x** | 21,712 (20,476) **0.30x** |  |  |
| 10505/dyn.ts:hasown_call#growth | 1.97, 3.60 | 1.86, 3.62 | 1.95, 3.94 |  |  |
| 10505/dyn.ts:hasown_method | 66.5 (64.2) | 76.4 (74.6) **1.39x** | 226 (225) **3.78x** |  |  |
| 10505/dyn.ts:hasown_method#wall | 149 (146) | 97.1 (93.6) **0.66x** | 281 (277) **1.77x** |  |  |
| 10505/dyn.ts:hasown_method#user | 144 (138) | 94.4 (90.3) **0.67x** | 277 (274) **1.86x** |  |  |
| 10505/dyn.ts:hasown_method#rss | 72,900 (72,720) | 21,712 (20,476) **0.30x** | 21,712 (20,476) **0.30x** |  |  |
| 10505/dyn.ts:hasown_method#growth | 1.93, 3.58 | 1.91, 3.75 | 1.96, 3.90 |  |  |
| 10505/dyn.ts:fn_call | 55.6 (53.8) | 65.6 (64.1) **1.18x** | 71.2 (69.3) **1.28x** |  |  |
| 10505/dyn.ts:fn_call#wall | 143 (139) | 87.7 (82.1) **0.54x** | 95.3 (87.8) **0.58x** |  |  |
| 10505/dyn.ts:fn_call#user | 136 (122) | 84.4 (79.7) **0.58x** | 92.3 (85.5) **0.62x** |  |  |
| 10505/dyn.ts:fn_call#rss | 73,796 (73,608) | 21,712 (20,476) **0.30x** | 21,712 (20,740) **0.30x** |  |  |
| 10505/dyn.ts:fn_call#growth | 2.27, 3.97 | 1.93, 3.78 | 1.95, 3.73 |  |  |
| 10505/dyn.ts:push_any | 81.6 (78.2) | 177 (174) **2.09x** | 731 (728) **8.55x** |  |  |
| 10505/dyn.ts:push_any#wall | 173 (167) | 225 (217) **1.11x** | 891 (882) **4.49x** |  |  |
| 10505/dyn.ts:push_any#user | 164 (158) | 223 (214) **1.21x** | 888 (879) **4.97x** |  |  |
| 10505/dyn.ts:push_any#rss | 74,858 (74,648) | 21,886 (20,476) **0.29x** | 21,712 (20,740) **0.30x** |  |  |
| 10505/dyn.ts:push_any#growth | 1.94, 3.69 | 1.95, 3.90 | 1.99, 3.99 |  |  |
| 10505/dyn.ts:push_typed | 87.1 (78.7) | 54 (51.8) **0.61x** | 66 (64.8) **0.83x** |  |  |
| 10505/dyn.ts:push_typed#wall | 181 (172) | 69.9 (66.7) **0.37x** | 85.8 (82.8) **0.47x** |  |  |
| 10505/dyn.ts:push_typed#user | 172 (159) | 67.5 (64) **0.38x** | 83.2 (78.6) **0.48x** |  |  |
| 10505/dyn.ts:push_typed#rss | 74,906 (74,648) | 21,712 (20,740) **0.30x** | 21,712 (20,740) **0.29x** |  |  |
| 10505/dyn.ts:push_typed#growth | 1.96, 3.70 | 1.75, 3.23 | 1.99, 3.77 |  |  |
| 10505/untyped.ts:fnproto_any | 15.3 (14.8) | 107 (104) **6.51x** | 118 (116) **7.41x** |  |  |
| 10505/untyped.ts:fnproto_any#wall | 97.5 (92.7) | 137 (130) **1.27x** | 148 (144) **1.41x** |  |  |
| 10505/untyped.ts:fnproto_any#user | 84 (76.8) | 133 (126) **1.47x** | 144 (139) **1.63x** |  |  |
| 10505/untyped.ts:fnproto_any#rss | 74,434 (74,276) | 21,712 (20,740) **0.30x** | 21,712 (20,740) **0.29x** |  |  |
| 10505/untyped.ts:fnproto_any#growth | 2.00, 4.01 | 1.93, 3.78 | 1.92, 3.76 |  |  |
| 10505/untyped.ts:hasown_call | 87.2 (83.2) | 155 (154) **2.11x** | 194 (193) **2.55x** |  |  |
| 10505/untyped.ts:hasown_call#wall | 176 (173) | 197 (191) **1.13x** | 241 (239) **1.36x** |  |  |
| 10505/untyped.ts:hasown_call#user | 172 (159) | 194 (188) **1.14x** | 237 (235) **1.38x** |  |  |
| 10505/untyped.ts:hasown_call#rss | 73,506 (73,236) | 21,712 (20,740) **0.30x** | 21,886 (20,740) **0.30x** |  |  |
| 10505/untyped.ts:hasown_call#growth | 1.91, 3.66 | 1.83, 3.61 | 1.95, 3.86 |  |  |
| 10505/untyped.ts:hasown_method | 64.3 (61.9) | 287 (286) **4.50x** | 230 (229) **3.57x** |  |  |
| 10505/untyped.ts:hasown_method#wall | 150 (145) | 355 (351) **2.26x** | 283 (281) **1.84x** |  |  |
| 10505/untyped.ts:hasown_method#user | 143 (135) | 352 (347) **2.45x** | 281 (277) **1.97x** |  |  |
| 10505/untyped.ts:hasown_method#rss | 73,310 (73,244) | 21,712 (20,740) **0.30x** | 21,712 (19,812) **0.30x** |  |  |
| 10505/untyped.ts:hasown_method#growth | 2.32, 3.90 | 1.99, 3.99 | 1.96, 3.90 |  |  |
| 10505/untyped.ts:fn_call | 56.3 (53.9) | 68.3 (67.6) **1.21x** | 75 (74.5) **1.33x** |  |  |
| 10505/untyped.ts:fn_call#wall | 143 (136) | 87.5 (86.8) **0.56x** | 95.9 (94) **0.60x** |  |  |
| 10505/untyped.ts:fn_call#user | 136 (129) | 83.8 (83.4) **0.59x** | 92.9 (89) **0.62x** |  |  |
| 10505/untyped.ts:fn_call#rss | 74,404 (74,176) | 21,712 (20,740) **0.29x** | 21,712 (20,476) **0.30x** |  |  |
| 10505/untyped.ts:fn_call#growth | 2.29, 3.69 | 1.89, 3.55 | 1.65, 3.17 |  |  |
| 10505/untyped.ts:push_any | 80.6 (78.6) | 608 (606) **6.59x** | 716 (713) **8.89x** |  |  |
| 10505/untyped.ts:push_any#wall | 176 (169) | 739 (736) **3.45x** | 868 (863) **4.70x** |  |  |
| 10505/untyped.ts:push_any#user | 170 (154) | 736 (732) **3.80x** | 865 (858) **5.10x** |  |  |
| 10505/untyped.ts:push_any#rss | 75,388 (75,152) | 21,712 (20,740) **0.29x** | 21,712 (20,476) **0.29x** |  |  |
| 10505/untyped.ts:push_any#growth | 1.96, 3.48 | 1.99, 4.00 | 2.00, 3.99 |  |  |
| 10527/bench.ts:buffer | 76.2 (72.4) | 649 (647) **8.80x** | 637 (635) **8.69x** |  |  |
| 10527/bench.ts:buffer#wall | 168 (164) | 796 (788) **4.57x** | 781 (775) **4.54x** |  |  |
| 10527/bench.ts:buffer#user | 160 (156) | 791 (784) **4.87x** | 776 (766) **4.85x** |  |  |
| 10527/bench.ts:buffer#rss | 75,030 (74,792) | 42,610 (42,484) **0.57x** | 42,748 (42,708) **0.57x** |  |  |
| 10527/bench.ts:buffer#growth | 1.80, 3.60 | 2.00, 4.00 | 2.00, 3.98 |  |  |
| 10527/bench.ts:object | 26.5 (25.2) | 33.5 (32.5) **1.26x** | 35.5 (34.9) **1.34x** |  |  |
| 10527/bench.ts:object#wall | 112 (105) | 46 (44.4) **0.36x** | 51.1 (49.6) **0.46x** |  |  |
| 10527/bench.ts:object#user | 100 (96.8) | 42.9 (42.1) **0.40x** | 47.8 (45.3) **0.48x** |  |  |
| 10527/bench.ts:object#rss | 74,848 (74,536) | 24,742 (24,612) **0.33x** | 25,648 (25,008) **0.34x** |  |  |
| 10527/bench.ts:object#growth | 1.81, 3.37 | 2.05, 3.67 | 1.86, 3.54 |  |  |
| 10527/bench.ts:forin | 115 (111) | 961 (958) **8.98x** | 932 (929) **8.74x** |  |  |
| 10527/bench.ts:forin#wall | 222 (214) | 1,176 (1,167) **5.30x** | 1,139 (1,132) **5.13x** |  |  |
| 10527/bench.ts:forin#user | 212 (205) | 1,170 (1,155) **5.54x** | 1,130 (1,125) **5.44x** |  |  |
| 10527/bench.ts:forin#rss | 75,062 (74,920) | 44,934 (44,808) **0.60x** | 45,048 (44,800) **0.60x** |  |  |
| 10527/bench.ts:forin#growth | 1.88, 3.56 | 1.99, 3.97 | 1.98, 3.94 |  |  |
| 10515/bench.ts:u8 | 42.7 (41.3) | 16.4 (13.5) **0.43x** | 14.2 (13.2) **0.44x** |  |  |
| 10515/bench.ts:u8#wall | 129 (124) | 24.5 (21.2) **0.18x** | 22.4 (20.6) **0.18x** |  |  |
| 10515/bench.ts:u8#user | 139 (128) | 22.8 (18.4) **0.16x** | 19.4 (17.5) **0.15x** |  |  |
| 10515/bench.ts:u8#rss | 75,870 (75,152) | 21,712 (20,476) **0.29x** | 21,712 (20,740) **0.29x** |  |  |
| 10515/bench.ts:u8#growth | 2.80, 4.72 | 2.25, 4.15 | 1.48, 3.01 |  |  |
| 10515/bench.ts:buffer | 42 (38.6) | 297 (296) **7.71x** | 227 (227) **6.21x** |  |  |
| 10515/bench.ts:buffer#wall | 127 (122) | 370 (366) **2.76x** | 284 (281) **2.22x** |  |  |
| 10515/bench.ts:buffer#user | 134 (123) | 366 (363) **2.73x** | 281 (276) **2.10x** |  |  |
| 10515/bench.ts:buffer#rss | 75,632 (74,404) | 21,886 (20,476) **0.29x** | 21,712 (20,476) **0.29x** |  |  |
| 10515/bench.ts:buffer#growth | 2.68, 4.54 | 1.98, 3.97 | 1.96, 3.91 |  |  |
| 10515/bench.ts:nanoid | 41.3 (39.3) | 456 (456) **14.24x** | 457 (456) **14.95x** |  |  |
| 10515/bench.ts:nanoid#wall | 126 (122) | 558 (556) **4.44x** | 562 (557) **4.75x** |  |  |
| 10515/bench.ts:nanoid#user | 137 (126) | 556 (552) **4.37x** | 558 (551) **4.67x** |  |  |
| 10515/bench.ts:nanoid#rss | 75,688 (75,072) | 21,712 (20,740) **0.29x** | 21,886 (20,124) **0.29x** |  |  |
| 10515/bench.ts:nanoid#growth | 2.64, 4.49 | 2.00, 4.00 | 2.00, 3.99 |  |  |
| 10515/bench.ts:u8any | 44.4 (39.5) | 541 (540) **15.22x** | 602 (601) **18.03x** |  |  |
| 10515/bench.ts:u8any#wall | 131 (119) | 661 (656) **4.89x** | 737 (730) **5.62x** |  |  |
| 10515/bench.ts:u8any#user | 136 (120) | 658 (653) **4.85x** | 734 (727) **5.61x** |  |  |
| 10515/bench.ts:u8any#rss | 75,506 (74,760) | 21,712 (20,740) **0.29x** | 21,712 (20,740) **0.29x** |  |  |
| 10515/bench.ts:u8any#growth | 2.73, 4.69 | 2.00, 4.00 | 2.00, 3.99 |  |  |
| 10515/bench.ts:u16 | 40.5 (38.1) | 15.9 (13.1) **0.39x** | 14.9 (13.7) **0.43x** |  |  |
| 10515/bench.ts:u16#wall | 127 (118) | 23.9 (20.9) **0.17x** | 22.9 (21.5) **0.19x** |  |  |
| 10515/bench.ts:u16#user | 129 (120) | 21.3 (16.9) **0.17x** | 20.6 (18.1) **0.16x** |  |  |
| 10515/bench.ts:u16#rss | 75,052 (74,404) | 21,712 (20,740) **0.29x** | 21,712 (20,476) **0.29x** |  |  |
| 10515/bench.ts:u16#growth | 2.55, 4.41 | 2.11, 3.85 | 2.08, 3.88 |  |  |
| 10515/bench.ts:u16any | 40.4 (37.4) | 396 (395) **10.83x** | 464 (463) **12.61x** |  |  |
| 10515/bench.ts:u16any#wall | 126 (120) | 485 (483) **3.69x** | 566 (564) **4.29x** |  |  |
| 10515/bench.ts:u16any#user | 126 (118) | 482 (478) **3.83x** | 563 (559) **4.48x** |  |  |
| 10515/bench.ts:u16any#rss | 75,320 (74,408) | 21,886 (20,124) **0.29x** | 21,886 (20,740) **0.29x** |  |  |
| 10515/bench.ts:u16any#growth | 2.25, 4.44 | 2.00, 4.00 | 2.00, 4.00 |  |  |
| 10515/untyped.ts:u8any | 77.5 (72.9) | 612 (610) **8.82x** | 603 (602) **8.89x** |  |  |
| 10515/untyped.ts:u8any#wall | 170 (165) | 744 (742) **4.38x** | 734 (730) **4.32x** |  |  |
| 10515/untyped.ts:u8any#user | 180 (169) | 741 (739) **4.22x** | 730 (723) **4.18x** |  |  |
| 10515/untyped.ts:u8any#rss | 76,124 (75,304) | 21,712 (20,740) **0.29x** | 21,712 (20,476) **0.29x** |  |  |
| 10515/untyped.ts:u8any#growth | 2.33, 3.80 | 2.00, 4.00 | 1.99, 3.99 |  |  |
| 10515/untyped.ts:u16any | 80 (70.2) | 611 (610) **8.78x** | 611 (610) **8.98x** |  |  |
| 10515/untyped.ts:u16any#wall | 169 (158) | 745 (741) **4.25x** | 745 (741) **4.40x** |  |  |
| 10515/untyped.ts:u16any#user | 177 (156) | 742 (738) **4.21x** | 742 (736) **4.22x** |  |  |
| 10515/untyped.ts:u16any#rss | 76,190 (75,404) | 21,712 (20,476) **0.29x** | 21,712 (20,476) **0.29x** |  |  |
| 10515/untyped.ts:u16any#growth | 2.88, 5.02 | 2.00, 4.00 | 2.00, 3.99 |  |  |
| 10515/untyped.ts:nanoid | 80.2 (73.6) | 435 (434) **6.72x** | 458 (457) **7.03x** |  |  |
| 10515/untyped.ts:nanoid#wall | 173 (167) | 535 (530) **3.35x** | 569 (558) **3.45x** |  |  |
| 10515/untyped.ts:nanoid#user | 183 (171) | 531 (527) **3.33x** | 563 (554) **3.44x** |  |  |
| 10515/untyped.ts:nanoid#rss | 75,642 (75,416) | 21,712 (20,476) **0.29x** | 21,712 (20,124) **0.29x** |  |  |
| 10515/untyped.ts:nanoid#growth | 2.50, 3.85 | 2.00, 4.00 | 1.98, 3.96 |  |  |
| 10501/bench.ts:public | 37.3 (35.2) | 75.5 (75.2) **2.11x** | 232 (231) **6.03x** |  |  |
| 10501/bench.ts:public#wall | 118 (115) | 94.6 (94.1) **0.88x** | 290 (284) **2.21x** |  |  |
| 10501/bench.ts:public#user | 110 (107) | 92.2 (90.8) **0.92x** | 286 (280) **2.36x** |  |  |
| 10501/bench.ts:public#rss | 72,834 (72,644) | 21,886 (20,476) **0.30x** | 21,712 (18,660) **0.30x** |  |  |
| 10501/bench.ts:public#growth | 2.29, 4.41 | 1.97, 3.93 | 1.98, 3.97 |  |  |
| 10501/bench.ts:private | 38.3 (36.8) | 157 (156) **4.11x** | 724 (719) **17.54x** |  |  |
| 10501/bench.ts:private#wall | 119 (113) | 195 (195) **1.53x** | 882 (869) **6.17x** |  |  |
| 10501/bench.ts:private#user | 112 (108) | 192 (192) **1.61x** | 879 (866) **6.75x** |  |  |
| 10501/bench.ts:private#rss | 72,998 (72,744) | 21,712 (20,740) **0.30x** | 21,886 (20,740) **0.30x** |  |  |
| 10501/bench.ts:private#growth | 2.09, 4.34 | 1.94, 3.87 | 1.99, 3.99 |  |  |
| 10501/bench.ts:private_field_rw | 19.1 (18.8) | 163 (162) **7.92x** | 161 (160) **8.10x** |  |  |
| 10501/bench.ts:private_field_rw#wall | 95.6 (91.9) | 201 (199) **2.10x** | 203 (198) **2.12x** |  |  |
| 10501/bench.ts:private_field_rw#user | 88.5 (84.4) | 197 (196) **2.30x** | 200 (195) **2.37x** |  |  |
| 10501/bench.ts:private_field_rw#rss | 73,154 (72,728) | 21,886 (20,740) **0.30x** | 21,712 (20,476) **0.30x** |  |  |
| 10501/bench.ts:private_field_rw#growth | 2.00, 4.04 | 1.98, 3.96 | 1.94, 3.87 |  |  |
| 10501/bench.ts:private_method_call | 19 (18.7) | 132 (132) **7.03x** | 552 (550) **22.21x** |  |  |
| 10501/bench.ts:private_method_call#wall | 97.7 (92.9) | 163 (162) **1.82x** | 671 (668) **5.87x** |  |  |
| 10501/bench.ts:private_method_call#user | 90 (84.8) | 160 (158) **2.01x** | 668 (665) **6.57x** |  |  |
| 10501/bench.ts:private_method_call#rss | 73,180 (72,984) | 21,712 (20,124) **0.30x** | 21,712 (20,740) **0.30x** |  |  |
| 10501/bench.ts:private_method_call#growth | 1.97, 3.96 | 1.99, 3.97 | 2.00, 3.99 |  |  |
| 10495/bench.ts:own3 | 47.8 (45.5) | 78.8 (76.3) **2.11x** | 98.3 (95.6) **2.61x** |  |  |
| 10495/bench.ts:own3#wall | 135 (127) | 104 (96.7) **0.77x** | 123 (120) **0.91x** |  |  |
| 10495/bench.ts:own3#user | 128 (117) | 101 (93.3) **0.79x** | 120 (116) **0.94x** |  |  |
| 10495/bench.ts:own3#rss | 73,436 (73,280) | 21,712 (20,476) **0.30x** | 21,712 (20,740) **0.30x** |  |  |
| 10495/bench.ts:own3#growth | 2.37, 4.49 | 1.91, 3.75 | 1.94, 3.80 |  |  |
| 10495/bench.ts:absent3 | 8.75 (8.6) | 374 (372) **48.79x** | 406 (404) **49.28x** |  |  |
| 10495/bench.ts:absent3#wall | 83.3 (81.3) | 461 (456) **5.17x** | 500 (492) **5.32x** |  |  |
| 10495/bench.ts:absent3#user | 76.2 (67.2) | 458 (453) **5.93x** | 497 (488) **6.11x** |  |  |
| 10495/bench.ts:absent3#rss | 73,160 (73,000) | 21,712 (20,476) **0.30x** | 21,712 (20,740) **0.30x** |  |  |
| 10495/bench.ts:absent3#growth | 1.99, 4.20 | 2.01, 4.04 | 1.99, 3.98 |  |  |
| 10495/bench.ts:literal_absent3 | 36.7 (33.8) | 197 (195) **5.07x** | 353 (351) **9.55x** |  |  |
| 10495/bench.ts:literal_absent3#wall | 121 (115) | 247 (242) **1.65x** | 436 (430) **3.04x** |  |  |
| 10495/bench.ts:literal_absent3#user | 112 (106) | 245 (239) **1.91x** | 433 (427) **3.54x** |  |  |
| 10495/bench.ts:literal_absent3#rss | 73,308 (72,992) | 21,886 (20,476) **0.30x** | 21,712 (20,476) **0.30x** |  |  |
| 10495/bench.ts:literal_absent3#growth | 2.10, 4.15 | 1.96, 3.92 | 1.99, 4.01 |  |  |
| 10495/bench.ts:proto_data3 | 10.3 (10.1) | 889 (885) **79.22x** | 922 (919) **80.00x** |  |  |
| 10495/bench.ts:proto_data3#wall | 85.7 (83.5) | 1,080 (1,070) **11.48x** | 1,117 (1,109) **11.63x** |  |  |
| 10495/bench.ts:proto_data3#user | 80.1 (69.9) | 1,076 (1,066) **13.25x** | 1,114 (1,105) **13.44x** |  |  |
| 10495/bench.ts:proto_data3#rss | 73,188 (73,116) | 21,712 (20,740) **0.30x** | 21,886 (20,476) **0.30x** |  |  |
| 10495/bench.ts:proto_data3#growth | 1.98, 4.23 | 2.01, 4.00 | 2.00, 3.98 |  |  |
| 10495/bench.ts:lru_plain | 13.3 (12.7) | 75.5 (75.2) **6.00x** | 124 (123) **9.38x** |  |  |
| 10495/bench.ts:lru_plain#wall | 89.7 (88.3) | 94.4 (93.9) **1.08x** | 154 (153) **1.68x** |  |  |
| 10495/bench.ts:lru_plain#user | 83.7 (82) | 91.2 (90.1) **1.21x** | 151 (149) **1.88x** |  |  |
| 10495/bench.ts:lru_plain#rss | 73,570 (73,364) | 21,712 (20,476) **0.30x** | 21,712 (20,740) **0.30x** |  |  |
| 10495/bench.ts:lru_plain#growth | 1.98, 4.18 | 2.00, 3.96 | 1.95, 3.86 |  |  |
| 10495/bench.ts:lru_get_opts | 14 (12.8) | 103 (101) **6.87x** | 495 (494) **26.89x** |  |  |
| 10495/bench.ts:lru_get_opts#wall | 95.7 (89.9) | 132 (130) **1.25x** | 612 (604) **4.91x** |  |  |
| 10495/bench.ts:lru_get_opts#user | 85.9 (78.9) | 127 (124) **1.37x** | 609 (597) **5.62x** |  |  |
| 10495/bench.ts:lru_get_opts#rss | 75,416 (75,156) | 25,092 (24,456) **0.30x** | 22,408 (22,336) **0.30x** |  |  |
| 10495/bench.ts:lru_get_opts#growth | 2.19, 4.10 | 1.87, 3.66 | 2.01, 3.99 |  |  |
| 10495/bench.ts:str_length | 10.2 (10.1) | 19.8 (18.8) **1.94x** | 53.3 (50) **5.29x** |  |  |
| 10495/bench.ts:str_length#wall | 85.9 (83) | 29.1 (27.4) **0.30x** | 66 (64.3) **0.74x** |  |  |
| 10495/bench.ts:str_length#user | 79.4 (76.5) | 26.3 (25.1) **0.33x** | 62.6 (61.5) **0.80x** |  |  |
| 10495/bench.ts:str_length#rss | 73,244 (72,996) | 21,712 (20,740) **0.30x** | 21,886 (20,476) **0.30x** |  |  |
| 10495/bench.ts:str_length#growth | 1.99, 4.70 | 1.79, 2.96 | 1.54, 2.97 |  |  |
| 10495/bench.ts:str_ctor_name | 173 (171) | 550 (547) **3.12x** | 552 (550) **3.18x** |  |  |
| 10495/bench.ts:str_ctor_name#wall | 286 (278) | 668 (663) **2.24x** | 671 (668) **2.33x** |  |  |
| 10495/bench.ts:str_ctor_name#user | 280 (269) | 665 (661) **2.33x** | 667 (664) **2.39x** |  |  |
| 10495/bench.ts:str_ctor_name#rss | 73,240 (73,124) | 21,712 (20,740) **0.30x** | 21,886 (20,476) **0.30x** |  |  |
| 10495/bench.ts:str_ctor_name#growth | 1.92, 3.79 | 1.91, 4.02 | 1.98, 4.02 |  |  |
| 10495/miss.js:hit_plain | 10.4 (10.4) | 68.3 (60.4) **3.76x** | 17.8 (17) **1.14x** |  |  |
| 10495/miss.js:hit_plain#wall | 41.6 (39) | 84.9 (74.8) **1.39x** | 24.9 (23.7) **0.46x** |  |  |
| 10495/miss.js:hit_plain#user | 34 (31.3) | 82.5 (71.6) **1.53x** | 22.5 (20.9) **0.49x** |  |  |
| 10495/miss.js:hit_plain#rss | 55,018 (54,932) | 21,886 (20,476) **0.40x** | 21,712 (20,476) **0.40x** |  |  |
| 10495/miss.js:hit_plain#growth | 2.01, 3.99 | 2.08, 4.20 | 2.60, 3.66 |  |  |
| 10495/miss.js:miss_plain | 5.5 (5.46) | 141 (138) **16.64x** | 138 (135) **17.09x** |  |  |
| 10495/miss.js:miss_plain#wall | 34.1 (33.2) | 179 (174) **3.26x** | 172 (169) **3.36x** |  |  |
| 10495/miss.js:miss_plain#user | 25.2 (22.3) | 176 (171) **4.25x** | 168 (167) **4.33x** |  |  |
| 10495/miss.js:miss_plain#rss | 55,154 (55,052) | 21,712 (20,124) **0.40x** | 21,886 (20,740) **0.40x** |  |  |
| 10495/miss.js:miss_plain#growth | 1.97, 3.92 | 1.85, 3.51 | 1.88, 3.71 |  |  |
| 10495/miss.js:miss_class | 5.5 (5.45) | 166 (165) **23.50x** | 175 (168) **23.60x** |  |  |
| 10495/miss.js:miss_class#wall | 34.5 (33.1) | 208 (205) **4.51x** | 221 (210) **4.58x** |  |  |
| 10495/miss.js:miss_class#user | 26.8 (24) | 205 (202) **5.54x** | 219 (206) **5.65x** |  |  |
| 10495/miss.js:miss_class#rss | 55,152 (55,092) | 21,712 (20,476) **0.40x** | 21,712 (20,740) **0.40x** |  |  |
| 10495/miss.js:miss_class#growth | 1.96, 3.94 | 2.05, 3.88 | 1.94, 3.88 |  |  |
| 10495/miss.js:miss_create | 5.5 (5.47) | 112 (111) **15.05x** | 116 (115) **14.63x** |  |  |
| 10495/miss.js:miss_create#wall | 34.3 (33.9) | 141 (138) **3.07x** | 147 (144) **2.95x** |  |  |
| 10495/miss.js:miss_create#user | 29.3 (25.6) | 138 (136) **3.71x** | 144 (140) **3.55x** |  |  |
| 10495/miss.js:miss_create#rss | 55,156 (55,136) | 21,712 (20,740) **0.39x** | 21,886 (20,740) **0.40x** |  |  |
| 10495/miss.js:miss_create#growth | 1.98, 3.96 | 2.00, 3.78 | 1.91, 3.65 |  |  |
| 10509/args.cjs:read_arguments | 19.5 (19.4) | 180 (179) **10.17x** | 185 (184) **10.50x** |  |  |
| 10509/args.cjs:read_arguments#wall | 60.3 (56.9) | 226 (224) **3.40x** | 231 (229) **3.37x** |  |  |
| 10509/args.cjs:read_arguments#user | 51.6 (49.5) | 222 (218) **3.96x** | 227 (225) **3.90x** |  |  |
| 10509/args.cjs:read_arguments#rss | 57,442 (57,072) | 23,062 (22,988) **0.40x** | 23,252 (23,032) **0.41x** |  |  |
| 10509/args.cjs:read_arguments#growth | 1.99, 3.96 | 1.95, 3.91 | 1.94, 3.87 |  |  |
| 10509/args.cjs:read_named | 4.12 (4.1) | 22.5 (15.6) **3.00x** | 28.4 (27.6) **4.76x** |  |  |
| 10509/args.cjs:read_named#wall | 40 (36.1) | 32.3 (23.6) **0.52x** | 39.8 (37.2) **0.74x** |  |  |
| 10509/args.cjs:read_named#user | 31.5 (29.5) | 27.9 (20.7) **0.57x** | 36.4 (31.9) **0.88x** |  |  |
| 10509/args.cjs:read_named#rss | 57,198 (56,948) | 23,086 (22,416) **0.39x** | 22,620 (22,608) **0.40x** |  |  |
| 10509/args.cjs:read_named#growth | 1.98, 3.96 | 2.27, 4.21 | 1.89, 3.81 |  |  |
| 10509/args.cjs:escape_arguments | 18.7 (18.1) | 117 (112) **5.43x** | 345 (344) **13.12x** |  |  |
| 10509/args.cjs:escape_arguments#wall | 58.9 (54.2) | 151 (144) **1.89x** | 425 (423) **4.54x** |  |  |
| 10509/args.cjs:escape_arguments#user | 55 (47.5) | 146 (139) **2.09x** | 420 (417) **5.00x** |  |  |
| 10509/args.cjs:escape_arguments#rss | 63,780 (63,476) | 27,322 (27,196) **0.42x** | 35,840 (35,712) **0.56x** |  |  |
| 10509/args.cjs:escape_arguments#growth | 1.66, 3.01 | 1.90, 3.68 | 1.98, 3.96 |  |  |
| 10509/args.cjs:escape_rest | 20.7 (20.1) | 118 (117) **4.85x** | 321 (319) **11.13x** |  |  |
| 10509/args.cjs:escape_rest#wall | 61.7 (59.9) | 147 (146) **1.73x** | 397 (393) **3.94x** |  |  |
| 10509/args.cjs:escape_rest#user | 58.1 (55.8) | 143 (140) **1.94x** | 393 (385) **4.52x** |  |  |
| 10509/args.cjs:escape_rest#rss | 64,166 (63,480) | 24,514 (24,484) **0.38x** | 35,844 (35,712) **0.55x** |  |  |
| 10509/args.cjs:escape_rest#growth | 1.66, 3.07 | 1.96, 3.84 | 1.99, 3.98 |  |  |
| 10509/args-sloppy.cjs:read_arguments | 4.08 (4.04) | 41.9 (39.5) **10.26x** | 43.7 (40.1) **10.23x** |  |  |
| 10509/args-sloppy.cjs:read_arguments#wall | 41 (39.9) | 55.9 (52.5) **1.05x** | 62 (53) **1.05x** |  |  |
| 10509/args-sloppy.cjs:read_arguments#user | 34 (27.7) | 51.4 (48.1) **1.16x** | 58.4 (46.8) **1.22x** |  |  |
| 10509/args-sloppy.cjs:read_arguments#rss | 57,332 (57,204) | 23,078 (22,416) **0.40x** | 23,206 (22,544) **0.41x** |  |  |
| 10509/args-sloppy.cjs:read_arguments#growth | 1.54, 2.98 | 2.00, 3.83 | 2.07, 3.93 |  |  |
| 10509/args-sloppy.cjs:escape_arguments | 26.4 (25.8) | 186 (185) **6.19x** | 414 (413) **12.05x** |  |  |
| 10509/args-sloppy.cjs:escape_arguments#wall | 72.9 (71) | 238 (231) **2.43x** | 510 (507) **4.62x** |  |  |
| 10509/args-sloppy.cjs:escape_arguments#user | 67.1 (63.7) | 234 (227) **2.71x** | 505 (502) **5.16x** |  |  |
| 10509/args-sloppy.cjs:escape_arguments#rss | 72,444 (72,048) | 24,668 (24,500) **0.34x** | 35,770 (35,660) **0.49x** |  |  |
| 10509/args-sloppy.cjs:escape_arguments#growth | 1.44, 2.86 | 1.95, 3.95 | 2.00, 3.99 |  |  |
| 10871/fixture.js:plain | 33 (33) | 43 (39.7) **1.01x** | 126 (126) **3.41x** |  |  |
| 10871/fixture.js:plain#wall | 71.5 (67.8) | 55.6 (52.3) **0.64x** | 154 (154) **2.00x** |  |  |
| 10871/fixture.js:plain#user | 62.5 (57.9) | 53.3 (49.8) **0.69x** | 151 (150) **2.19x** |  |  |
| 10871/fixture.js:plain#rss | 56,564 (56,208) | 21,712 (20,476) **0.38x** | 21,712 (20,740) **0.39x** |  |  |
| 10871/fixture.js:plain#growth | 2.00, 4.01 | 1.19, 2.30 | 1.97, 3.91 |  |  |
| 10871/fixture.js:desc | 33.1 (32.9) | 38.8 (38) **0.91x** | 1,013 (1,010) **20.46x** |  |  |
| 10871/fixture.js:desc#wall | 72.8 (71.8) | 50 (49.3) **0.56x** | 1,231 (1,225) **11.78x** |  |  |
| 10871/fixture.js:desc#user | 64.5 (59.8) | 47.2 (45.8) **0.60x** | 1,229 (1,222) **13.14x** |  |  |
| 10871/fixture.js:desc#rss | 56,546 (56,172) | 21,712 (20,740) **0.38x** | 21,712 (20,476) **0.38x** |  |  |
| 10871/fixture.js:desc#growth | 1.99, 3.98 | 1.98, 3.93 | 2.00, 3.99 |  |  |
| 10871/untyped.ts:plain | 8.73 (8.29) | 14.2 (10.1) **0.87x** | 34.4 (34.1) **3.21x** |  |  |
| 10871/untyped.ts:plain#wall | 88.3 (84.5) | 21.2 (15.7) **0.18x** | 44.1 (42.9) **0.50x** |  |  |
| 10871/untyped.ts:plain#user | 77.4 (71.5) | 19.6 (12.8) **0.17x** | 41.1 (39.8) **0.54x** |  |  |
| 10871/untyped.ts:plain#rss | 74,288 (74,116) | 21,712 (20,740) **0.29x** | 21,712 (20,476) **0.29x** |  |  |
| 10871/untyped.ts:plain#growth | 1.81, 3.80 | 1.41, 2.39 | 1.82, 3.49 |  |  |
| 10871/untyped.ts:desc | 8.57 (8.33) | 222 (222) **15.78x** | 259 (259) **19.41x** |  |  |
| 10871/untyped.ts:desc#wall | 88.4 (86.2) | 276 (274) **2.38x** | 322 (319) **2.85x** |  |  |
| 10871/untyped.ts:desc#user | 78.7 (71.7) | 274 (272) **2.98x** | 317 (314) **3.52x** |  |  |
| 10871/untyped.ts:desc#rss | 74,410 (74,128) | 21,712 (20,740) **0.29x** | 21,712 (20,676) **0.29x** |  |  |
| 10871/untyped.ts:desc#growth | 2.01, 5.61 | 1.93, 3.85 | 1.91, 3.80 |  |  |
| 10166/regex-test-literal.ts:100 | 0.00393 (0.00372) | 0.012 (0.0119) **3.08x** | 0.0122 (0.0121) **3.10x** |  |  |
| 10166/regex-test-literal.ts:100#wall | 419 (416) | 345 (344) **0.86x** | 346 (346) **0.87x** |  |  |
| 10166/regex-test-literal.ts:100#user | 433 (425) | 341 (338) **0.84x** | 343 (341) **0.84x** |  |  |
| 10166/regex-test-literal.ts:100#rss | 77,712 (77,400) | 23,478 (23,424) **0.30x** | 21,738 (21,676) **0.28x** |  |  |
| 10166/regex-test-literal.ts:1000 | 0.0379 (0.0377) | 0.123 (0.122) **3.12x** | 0.126 (0.124) **3.27x** |  |  |
| 10166/regex-test-literal.ts:1000#wall | 414 (411) | 344 (343) **0.87x** | 345 (345) **0.87x** |  |  |
| 10166/regex-test-literal.ts:1000#user | 414 (408) | 340 (338) **0.86x** | 341 (338) **0.86x** |  |  |
| 10166/regex-test-literal.ts:1000#rss | 76,952 (76,760) | 23,504 (23,368) **0.30x** | 21,922 (21,684) **0.28x** |  |  |
| 10166/regex-test-literal.ts:10000 | 0.37 (0.366) | 1.25 (1.24) **3.39x** | 1.28 (1.26) **3.47x** |  |  |
| 10166/regex-test-literal.ts:10000#wall | 420 (417) | 348 (346) **0.88x** | 350 (347) **0.88x** |  |  |
| 10166/regex-test-literal.ts:10000#user | 415 (403) | 343 (339) **0.88x** | 344 (343) **0.89x** |  |  |
| 10166/regex-test-literal.ts:10000#rss | 78,580 (78,356) | 25,864 (25,736) **0.30x** | 25,866 (25,700) **0.30x** |  |  |
| 10166/regex-test-literal.ts:100000 | 3.52 (3.45) | 12.6 (12.5) **3.46x** | 12.8 (12.6) **3.51x** |  |  |
| 10166/regex-test-literal.ts:100000#wall | 444 (438) | 400 (391) **0.91x** | 407 (398) **0.92x** |  |  |
| 10166/regex-test-literal.ts:100000#user | 437 (421) | 392 (384) **0.91x** | 399 (390) **0.92x** |  |  |
| 10166/regex-test-literal.ts:100000#rss | 96,214 (95,936) | 64,294 (64,236) **0.63x** | 64,364 (64,244) **0.63x** |  |  |
| 10166/regex-test-literal.ts:1000000 | 36.1 (35.7) | 128 (126) **3.55x** | 129 (128) **3.57x** |  |  |
| 10166/regex-test-literal.ts:1000000#wall | 773 (759) | 1,741 (1,716) **1.88x** | 1,766 (1,741) **1.92x** |  |  |
| 10166/regex-test-literal.ts:1000000#user | 826 (804) | 1,726 (1,702) **1.74x** | 1,747 (1,720) **1.78x** |  |  |
| 10166/regex-test-literal.ts:1000000#rss | 219,438 (217,496) | 130,170 (130,068) **0.60x** | 130,142 (130,020) **0.60x** |  |  |
| 10166/regex-test-literal-unicode.ts:100 | 0.00383 (0.00376) | 0.0127 (0.0125) **3.27x** | 0.013 (0.0127) **3.39x** |  |  |
| 10166/regex-test-literal-unicode.ts:100#wall | 418 (415) | 344 (344) **0.86x** | 346 (346) **0.87x** |  |  |
| 10166/regex-test-literal-unicode.ts:100#user | 434 (424) | 341 (339) **0.84x** | 342 (340) **0.84x** |  |  |
| 10166/regex-test-literal-unicode.ts:100#rss | 77,728 (77,144) | 23,476 (23,468) **0.30x** | 21,932 (21,676) **0.28x** |  |  |
| 10166/regex-test-literal-unicode.ts:1000 | 0.0384 (0.0382) | 0.13 (0.128) **3.37x** | 0.131 (0.13) **3.40x** |  |  |
| 10166/regex-test-literal-unicode.ts:1000#wall | 413 (411) | 344 (343) **0.87x** | 345 (345) **0.88x** |  |  |
| 10166/regex-test-literal-unicode.ts:1000#user | 408 (399) | 339 (337) **0.86x** | 341 (340) **0.86x** |  |  |
| 10166/regex-test-literal-unicode.ts:1000#rss | 76,884 (76,500) | 23,498 (23,396) **0.30x** | 21,788 (21,664) **0.28x** |  |  |
| 10166/regex-test-literal-unicode.ts:10000 | 0.372 (0.372) | 1.32 (1.31) **3.51x** | 1.33 (1.32) **3.56x** |  |  |
| 10166/regex-test-literal-unicode.ts:10000#wall | 419 (416) | 350 (346) **0.87x** | 351 (348) **0.87x** |  |  |
| 10166/regex-test-literal-unicode.ts:10000#user | 412 (406) | 345 (340) **0.88x** | 346 (343) **0.88x** |  |  |
| 10166/regex-test-literal-unicode.ts:10000#rss | 78,572 (78,532) | 25,714 (23,792) **0.30x** | 24,718 (23,136) **0.30x** |  |  |
| 10166/regex-test-literal-unicode.ts:100000 | 3.62 (3.49) | 13.3 (13.2) **3.67x** | 13.5 (13.3) **3.69x** |  |  |
| 10166/regex-test-literal-unicode.ts:100000#wall | 445 (440) | 409 (402) **0.92x** | 415 (409) **0.93x** |  |  |
| 10166/regex-test-literal-unicode.ts:100000#user | 431 (418) | 400 (398) **0.93x** | 406 (400) **0.94x** |  |  |
| 10166/regex-test-literal-unicode.ts:100000#rss | 96,888 (96,748) | 70,540 (70,492) **0.69x** | 70,674 (70,608) **0.70x** |  |  |
| 10166/regex-test-literal-unicode.ts:1000000 | 35 (34.9) | 133 (132) **3.64x** | 135 (134) **3.68x** |  |  |
| 10166/regex-test-literal-unicode.ts:1000000#wall | 707 (697) | 1,773 (1,760) **2.04x** | 1,820 (1,807) **2.08x** |  |  |
| 10166/regex-test-literal-unicode.ts:1000000#user | 699 (690) | 1,752 (1,738) **2.08x** | 1,799 (1,784) **2.13x** |  |  |
| 10166/regex-test-literal-unicode.ts:1000000#rss | 197,854 (197,264) | 160,014 (160,008) **0.81x** | 160,080 (159,952) **0.81x** |  |  |
| 10166/standalone.ts#split ascii n=1000 ok | 0.35 (0.3) | 1.4 (1) **4.50x** | 2.75 (2.3) **8.75x** |  |  |
| 10166/standalone.ts#split unicode n=1000 ok | 4.25 (1) | 3.15 (2.5) **0.52x** | 2.6 (2.4) **0.47x** |  |  |
| 10166/standalone.ts#replace cb unicode n=1000 ok | 0.75 (0.6) | 1.7 (1.6) **2.25x** | 1.5 (1.5) **2.10x** |  |  |
| 10166/standalone.ts#exec global ascii n=1000 ok | 0.8 (0.7) | 1.4 (1.1) **1.27x** | 1.15 (1.1) **1.17x** |  |  |
| 10166/standalone.ts#split ascii n=2000 ok | 0.3 (0.3) | 0.9 (0.8) **2.50x** | 0.8 (0.8) **2.50x** |  |  |
| 10166/standalone.ts#split unicode n=2000 ok | 0.5 (0.5) | 5 (4.8) **10.00x** | 4.7 (4.6) **9.40x** |  |  |
| 10166/standalone.ts#replace cb unicode n=2000 ok | 0.6 (0.6) | 4.1 (2.9) **5.50x** | 3 (2.9) **5.17x** |  |  |
| 10166/standalone.ts#exec global ascii n=2000 ok | 1.05 (0.9) | 2.8 (2.2) **1.85x** | 3 (2.4) **1.86x** |  |  |
| 10166/standalone.ts#split ascii n=4000 ok | 1.05 (0.8) | 1.7 (1.6) **1.58x** | 1.7 (1.6) **1.67x** |  |  |
| 10166/standalone.ts#split unicode n=4000 ok | 1.1 (0.9) | 11.4 (9.8) **8.20x** | 9.5 (9.4) **7.25x** |  |  |
| 10166/standalone.ts#replace cb unicode n=4000 ok | 1.7 (1.6) | 6.1 (5.7) **3.59x** | 5.8 (5.8) **3.32x** |  |  |
| 10166/standalone.ts#exec global ascii n=4000 ok | 1.1 (0.9) | 4.75 (4.3) **4.08x** | 5.8 (5.1) **5.25x** |  |  |
| 10166/standalone.ts#split ascii n=10000 ok | 2.6 (2.2) | 4.2 (3.9) **1.41x** | 4.35 (4) **1.53x** |  |  |
| 10166/standalone.ts#split unicode n=10000 ok | 2.6 (1.7) | 33.1 (32.5) **12.73x** | 26.4 (25.7) **10.44x** |  |  |
| 10166/standalone.ts#replace cb unicode n=10000 ok | 4.85 (3.9) | 19.7 (19.5) **3.58x** | 18.8 (18.7) **3.57x** |  |  |
| 10166/standalone.ts#exec global ascii n=10000 ok | 4.1 (3.5) | 13.6 (13.5) **3.00x** | 11.7 (11.5) **2.39x** |  |  |
| 10166/standalone.ts#test literal-in-loop 1M ok | 83.1 (77) | 144 (142) **1.76x** | 125 (123) **1.50x** |  |  |
| 10166/standalone.ts#test hoisted regex 1M ok | 22.5 (22.4) | 105 (103) **4.67x** | 105 (103) **4.67x** |  |  |
| 10166/standalone.ts#wall | 395 (379) | 431 (424) **0.96x** | 431 (423) **0.96x** |  |  |
| 10166/standalone.ts#user | 475 (450) | 413 (405) **0.78x** | 412 (402) **0.78x** |  |  |
| 10166/standalone.ts#rss | 237,444 (221,884) | 119,264 (114,668) **0.51x** | 117,346 (117,204) **0.50x** |  |  |
| 10166/semantics.js | 17.6 (13.3) | 1.15 (0) **0.07x** | 2.54 (1.65) **0.14x** |  |  |
| 10166/semantics.js#wall | 25.8 (24.2) | 4.04 (3.52) **0.16x** | 5.09 (4.34) **0.20x** |  |  |
| 10166/semantics.js#user | 17.6 (13.3) | 1.15 (0) **0.07x** | 2.54 (1.65) **0.14x** |  |  |
| 10166/semantics.js#rss | 48,880 (48,860) | 21,712 (20,740) **0.45x** | 21,886 (20,476) **0.45x** |  |  |
| 10166/semantics-patched.js | 18.5 (16.7) |  |  |  |  |
| 10166/semantics-patched.js#wall | 26.4 (24.8) |  |  |  |  |
| 10166/semantics-patched.js#user | 18.5 (16.7) |  |  |  |  |
| 10166/semantics-patched.js#rss | 48,812 (48,796) |  |  |  |  |
| 13139/bigreg.ts | 125 (119) | 593 (585) **4.76x** | 590 (584) **4.74x** |  |  |
| 13139/bigreg.ts#wall | 137 (130) | 596 (589) **4.32x** | 594 (587) **4.35x** |  |  |
| 13139/bigreg.ts#user | 125 (119) | 593 (585) **4.76x** | 590 (584) **4.74x** |  |  |
| 13139/bigreg.ts#rss | 74,322 (74,140) | 21,712 (20,740) **0.29x** | 21,886 (20,784) **0.29x** |  |  |
| 13139/groups.ts:g0 | 25 (22.8) | 147 (145) **6.05x** | 147 (145) **5.93x** |  |  |
| 13139/groups.ts:g0#wall | 105 (103) | 186 (181) **1.38x** | 185 (183) **1.35x** |  |  |
| 13139/groups.ts:g0#user | 96.5 (89.3) | 184 (177) **1.68x** | 181 (177) **1.63x** |  |  |
| 13139/groups.ts:g0#rss | 75,036 (74,900) | 21,712 (21,060) **0.29x** | 21,712 (21,360) **0.29x** |  |  |
| 13139/groups.ts:g0#growth | 2.14, 4.18 | 1.98, 3.89 | 1.92, 3.76 |  |  |
| 13139/groups.ts:g1 | 27.9 (26.8) | 446 (444) **16.38x** | 435 (433) **16.42x** |  |  |
| 13139/groups.ts:g1#wall | 110 (106) | 550 (544) **4.52x** | 540 (530) **4.50x** |  |  |
| 13139/groups.ts:g1#user | 100 (95.3) | 547 (540) **5.12x** | 535 (524) **5.10x** |  |  |
| 13139/groups.ts:g1#rss | 75,134 (75,008) | 21,886 (21,064) **0.29x** | 21,712 (21,240) **0.29x** |  |  |
| 13139/groups.ts:g1#growth | 2.98, 4.33 | 1.98, 3.97 | 2.01, 3.98 |  |  |
| 13139/groups.ts:g18 | 63.4 (60) | 598 (593) **10.67x** | 586 (579) **10.72x** |  |  |
| 13139/groups.ts:g18#wall | 150 (148) | 733 (726) **4.58x** | 715 (704) **4.58x** |  |  |
| 13139/groups.ts:g18#user | 139 (133) | 728 (720) **5.18x** | 710 (701) **5.13x** |  |  |
| 13139/groups.ts:g18#rss | 75,412 (75,164) | 21,712 (21,004) **0.29x** | 21,886 (21,368) **0.29x** |  |  |
| 13139/groups.ts:g18#growth | 2.00, 3.83 | 1.99, 3.98 | 2.01, 4.02 |  |  |
| 13139/groups.ts:test18 | 28.9 (27.8) | 53.5 (50.5) **1.98x** | 50.9 (50) **1.92x** |  |  |
| 13139/groups.ts:test18#wall | 113 (101) | 67.6 (64.6) **0.60x** | 65.2 (63.9) **0.58x** |  |  |
| 13139/groups.ts:test18#user | 107 (95.2) | 65.4 (62.3) **0.64x** | 63.1 (61.6) **0.62x** |  |  |
| 13139/groups.ts:test18#rss | 73,142 (72,980) | 21,712 (19,812) **0.30x** | 21,712 (20,124) **0.30x** |  |  |
| 13139/groups.ts:test18#growth | 2.14, 4.72 | 2.04, 3.96 | 2.10, 3.84 |  |  |
| 13139/groups.ts:control | 0.475 (0.35) | 1.89 (1.59) **2.45x** | 3.33 (2.35) **4.19x** |  |  |
| 13139/groups.ts:control#wall | 69.3 (68.2) | 5.25 (4.96) **0.08x** | 6.56 (5.46) **0.10x** |  |  |
| 13139/groups.ts:control#user | 63.5 (58.4) | 2.91 (2.15) **0.05x** | 4.21 (2.62) **0.07x** |  |  |
| 13139/groups.ts:control#rss | 72,996 (72,744) | 21,886 (20,476) **0.30x** | 21,712 (20,476) **0.31x** |  |  |
| 13139/groups.ts:control#growth | 1.23, 2.27 | 2.09, 3.33 | 1.25, 2.30 |  |  |
| 17617/bench.ts:uuid_v4 | 163 (161) | 356 (354) **2.27x** | 357 (356) **2.28x** |  | 966 (963) **4.94x** |
| 17617/bench.ts:uuid_v4#wall | 297 (287) | 443 (436) **1.45x** | 445 (436) **1.44x** |  | 1,173 (1,167) **3.07x** |
| 17617/bench.ts:uuid_v4#user | 299 (281) | 339 (317) **1.01x** | 328 (309) **1.00x** |  | 1,053 (1,039) **2.62x** |
| 17617/bench.ts:uuid_v4#rss | 80,902 (78,884) | 26,612 (26,488) **0.33x** | 26,670 (26,540) **0.33x** |  | 27,204 (27,072) **0.34x** |
| 17617/bench.ts:uuid_v4#growth | 1.93, 3.82 | 2.00, 3.98 | 1.96, 3.91 |  | 2.00, 4.00 |
| 17617/bench.ts:read_only | 45.5 (42.5) | 168 (167) **3.93x** | 171 (168) **3.93x** |  | 752 (680) **13.50x** |
| 17617/bench.ts:read_only#wall | 135 (129) | 210 (208) **1.40x** | 214 (208) **1.46x** |  | 913 (827) **4.50x** |
| 17617/bench.ts:read_only#user | 127 (120) | 207 (204) **1.51x** | 211 (204) **1.57x** |  | 910 (824) **4.94x** |
| 17617/bench.ts:read_only#rss | 75,428 (75,348) | 21,886 (20,476) **0.29x** | 21,712 (20,476) **0.29x** |  | 21,712 (20,476) **0.29x** |
| 17617/bench.ts:read_only#growth | 2.00, 3.69 | 1.96, 3.89 | 1.98, 3.82 |  | 2.01, 4.02 |
| 17617/bench.ts:hoisted | 91.2 (87.5) | 317 (314) **3.14x** | 309 (307) **3.24x** |  | 327 (325) **3.28x** |
| 17617/bench.ts:hoisted#wall | 205 (196) | 392 (388) **1.63x** | 387 (379) **1.64x** |  | 404 (400) **1.68x** |
| 17617/bench.ts:hoisted#user | 211 (195) | 274 (257) **1.07x** | 280 (257) **1.11x** |  | 282 (249) **1.10x** |
| 17617/bench.ts:hoisted#rss | 80,792 (79,016) | 26,616 (26,424) **0.33x** | 26,542 (26,416) **0.33x** |  | 26,560 (26,308) **0.33x** |
| 17617/bench.ts:hoisted#growth | 1.97, 3.71 | 1.98, 3.96 | 1.95, 3.89 |  | 1.96, 3.93 |
| 17617/bench.ts:node_crypto | 92.2 (90.2) | 186 (185) **2.01x** | 186 (185) **2.02x** |  | 186 (186) **2.01x** |
| 17617/bench.ts:node_crypto#wall | 207 (201) | 231 (230) **1.04x** | 235 (231) **1.05x** |  | 237 (232) **1.03x** |
| 17617/bench.ts:node_crypto#user | 212 (201) | 112 (97.8) **0.49x** | 112 (106) **0.52x** |  | 122 (111) **0.48x** |
| 17617/bench.ts:node_crypto#rss | 80,478 (79,396) | 26,616 (25,400) **0.33x** | 26,544 (26,536) **0.33x** |  | 26,436 (26,432) **0.33x** |
| 17617/bench.ts:node_crypto#growth | 1.90, 3.56 | 1.93, 3.84 | 1.97, 3.87 |  | 1.94, 3.86 |
| 17663/modules.ts#no parent, same module | 4.75 (4.4) | 4.2 (4.1) **0.79x** | 4.6 (4.5) **0.85x** |  | 4.1 (4) **0.77x** |
| 17663/modules.ts#no parent, other module | 9.1 (8.8) | 12.3 (12.3) **1.34x** | 20.6 (20.5) **2.22x** |  | 18.6 (18.5) **2.08x** |
| 17663/modules.ts#with parent, same module | 22.5 (22.1) | 19 (19) **0.79x** | 36.2 (36.1) **1.63x** |  | 19 (19) **0.79x** |
| 17663/modules.ts#with parent, own modules | 24.2 (23.8) | 21.3 (21.2) **0.91x** | 168 (168) **8.72x** |  | 45.2 (45) **2.04x** |
| 17663/modules.ts#wall | 1,824 (1,808) | 1,618 (1,599) **0.86x** | 6,513 (6,490) **3.96x** |  | 2,463 (2,447) **1.35x** |
| 17663/modules.ts#user | 1,836 (1,821) | 1,609 (1,593) **0.85x** | 6,501 (6,475) **3.98x** |  | 2,456 (2,437) **1.34x** |
| 17663/modules.ts#rss | 77,094 (76,728) | 25,366 (25,312) **0.49x** | 38,152 (25,752) **0.50x** |  | 29,476 (25,284) **0.49x** |
| 17663/levels.ts:one1 | 45.9 (42.8) | 36.7 (35.5) **0.76x** | 81.4 (79.6) **1.87x** |  | 36.3 (35.6) **0.77x** |
| 17663/levels.ts:one1#wall | 145 (140) | 50 (48.6) **0.30x** | 111 (102) **0.69x** |  | 49.9 (48.4) **0.30x** |
| 17663/levels.ts:one1#user | 141 (130) | 45.1 (44) **0.31x** | 106 (98.3) **0.75x** |  | 47.7 (43.8) **0.32x** |
| 17663/levels.ts:one1#rss | 75,848 (75,676) | 25,734 (25,068) **0.33x** | 26,618 (25,796) **0.35x** |  | 25,268 (24,576) **0.33x** |
| 17663/levels.ts:one1#growth | 2.12, 4.35 | 2.00, 3.90 | 1.88, 3.69 |  | 2.00, 3.89 |
| 17663/levels.ts:per1 | 46.9 (45) | 71.4 (69.5) **1.61x** | 421 (419) **10.12x** |  | 90.5 (88.1) **2.00x** |
| 17663/levels.ts:per1#wall | 144 (141) | 98 (89.6) **0.61x** | 521 (513) **3.52x** |  | 116 (113) **0.73x** |
| 17663/levels.ts:per1#user | 135 (127) | 91.2 (86.3) **0.63x** | 517 (508) **3.79x** |  | 111 (107) **0.75x** |
| 17663/levels.ts:per1#rss | 75,816 (75,540) | 25,266 (24,880) **0.34x** | 26,484 (26,364) **0.35x** |  | 25,238 (24,556) **0.33x** |
| 17663/levels.ts:per1#growth | 2.01, 3.63 | 1.86, 3.67 | 1.99, 3.99 |  | 1.98, 3.86 |
| 17663/levels.ts:one4 | 121 (116) | 147 (146) **1.21x** | 303 (300) **2.55x** |  | 151 (148) **1.23x** |
| 17663/levels.ts:one4#wall | 240 (236) | 185 (184) **0.72x** | 375 (369) **1.52x** |  | 190 (185) **0.75x** |
| 17663/levels.ts:one4#user | 236 (229) | 182 (178) **0.73x** | 370 (364) **1.57x** |  | 185 (180) **0.76x** |
| 17663/levels.ts:one4#rss | 76,010 (75,844) | 24,894 (24,772) **0.33x** | 26,492 (26,364) **0.35x** |  | 24,568 (24,444) **0.32x** |
| 17663/levels.ts:one4#growth | 1.73, 3.29 | 1.89, 3.78 | 1.98, 3.95 |  | 1.95, 3.87 |
| 17663/levels.ts:per4 | 123 (120) | 321 (320) **3.59x** | 1,774 (1,762) **18.82x** |  | 362 (360) **3.87x** |
| 17663/levels.ts:per4#wall | 242 (231) | 403 (393) **2.03x** | 2,146 (2,131) **10.38x** |  | 444 (441) **2.20x** |
| 17663/levels.ts:per4#user | 238 (225) | 399 (388) **2.11x** | 2,141 (2,129) **10.84x** |  | 440 (437) **2.27x** |
| 17663/levels.ts:per4#rss | 76,038 (75,788) | 25,518 (25,412) **0.34x** | 26,426 (26,356) **0.35x** |  | 25,238 (25,192) **0.33x** |
| 17663/levels.ts:per4#growth | 1.90, 3.66 | 2.01, 4.01 | 2.01, 4.02 |  | 1.99, 3.99 |
| 17663/levels.ts:one8 | 217 (215) | 353 (352) **1.68x** | 891 (890) **3.54x** |  | 365 (364) **1.68x** |
| 17663/levels.ts:one8#wall | 360 (350) | 434 (432) **1.18x** | 1,082 (1,078) **2.45x** |  | 449 (446) **1.21x** |
| 17663/levels.ts:one8#user | 358 (353) | 431 (427) **1.20x** | 1,077 (1,074) **2.51x** |  | 445 (441) **1.23x** |
| 17663/levels.ts:one8#rss | 76,346 (76,176) | 25,738 (25,612) **0.34x** | 26,762 (26,536) **0.35x** |  | 25,274 (25,232) **0.33x** |
| 17663/levels.ts:one8#growth | 1.79, 3.56 | 1.99, 3.97 | 1.99, 3.97 |  | 1.99, 3.98 |
| 17663/levels.ts:per8 | 223 (220) | 900 (893) **7.30x** | 4,345 (4,321) **28.85x** |  | 978 (974) **7.34x** |
| 17663/levels.ts:per8#wall | 364 (359) | 1,094 (1,087) **4.91x** | 5,227 (5,192) **19.42x** |  | 1,186 (1,180) **5.03x** |
| 17663/levels.ts:per8#user | 365 (356) | 1,091 (1,083) **5.06x** | 5,220 (5,185) **19.95x** |  | 1,182 (1,175) **5.10x** |
| 17663/levels.ts:per8#rss | 76,448 (76,056) | 25,582 (25,408) **0.34x** | 26,682 (26,488) **0.35x** |  | 25,236 (25,192) **0.33x** |
| 17663/levels.ts:per8#growth | 2.00, 3.83 | 2.01, 3.99 | 2.00, 4.02 |  | 2.00, 4.01 |
| 17663/levels.ts:one16 | 475 (455) | 1,167 (1,164) **1.87x** | 2,344 (2,337) **5.93x** |  | 1,164 (1,163) **1.84x** |
| 17663/levels.ts:one16#wall | 685 (661) | 1,413 (1,408) **1.58x** | 2,827 (2,818) **4.88x** |  | 1,410 (1,405) **1.53x** |
| 17663/levels.ts:one16#user | 690 (671) | 1,410 (1,403) **1.56x** | 2,822 (2,811) **4.86x** |  | 1,405 (1,400) **1.52x** |
| 17663/levels.ts:one16#rss | 77,252 (77,156) | 25,764 (25,636) **0.33x** | 26,860 (26,680) **0.35x** |  | 25,302 (25,196) **0.33x** |
| 17663/levels.ts:one16#growth | 2.04, 3.87 | 2.00, 4.01 | 2.00, 3.99 |  | 2.00, 4.02 |
| 17663/levels.ts:per16 | 493 (452) | 2,637 (2,609) **8.69x** | 11,200 (11,159) **31.89x** |  | 3,082 (3,065) **10.60x** |
| 17663/levels.ts:per16#wall | 698 (649) | 3,164 (3,128) **7.22x** | 13,450 (13,403) **26.61x** |  | 3,711 (3,686) **8.88x** |
| 17663/levels.ts:per16#user | 707 (656) | 3,160 (3,123) **7.29x** | 13,444 (13,396) **26.87x** |  | 3,704 (3,680) **8.90x** |
| 17663/levels.ts:per16#rss | 77,354 (77,216) | 25,700 (25,396) **0.33x** | 26,682 (26,488) **0.34x** |  | 25,236 (25,080) **0.33x** |
| 17663/levels.ts:per16#growth | 1.99, 3.93 | 1.96, 3.94 | 2.01, 4.02 |  | 1.98, 4.00 |
| 18821/none.ts | 192 (186) | 59.9 (48.2) **0.28x** | 73.1 (62.1) **0.35x** |  | 57.9 (50.2) **0.30x** |
| 18821/none.ts#wall | 186 (179) | 80 (78.2) **0.43x** | 97.1 (93.9) **0.51x** |  | 82.5 (78.9) **0.44x** |
| 18821/none.ts#user | 192 (186) | 59.9 (48.2) **0.28x** | 73.1 (62.1) **0.35x** |  | 57.9 (50.2) **0.30x** |
| 18821/none.ts#rss | 78,300 (77,716) | 21,712 (20,740) **0.28x** | 21,712 (20,516) **0.28x** |  | 21,712 (20,476) **0.28x** |
| 18821/url.ts | 195 (184) | 60.8 (56.4) **0.31x** | 70.7 (64.4) **0.36x** |  | 59.3 (50.8) **0.32x** |
| 18821/url.ts#wall | 186 (178) | 89.3 (81.8) **0.45x** | 96.2 (91.7) **0.50x** |  | 81.9 (80.3) **0.46x** |
| 18821/url.ts#user | 195 (184) | 60.8 (56.4) **0.31x** | 70.7 (64.4) **0.36x** |  | 59.3 (50.8) **0.32x** |
| 18821/url.ts#rss | 78,630 (77,720) | 21,886 (20,740) **0.28x** | 21,886 (20,740) **0.28x** |  | 21,886 (20,476) **0.28x** |
| 18821/params.ts | 198 (186) | 60.3 (46.1) **0.30x** | 75.1 (69.7) **0.38x** |  | 72.2 (67.5) **0.36x** |
| 18821/params.ts#wall | 190 (184) | 83.7 (80.7) **0.46x** | 100 (96.3) **0.52x** |  | 97.7 (93.8) **0.52x** |
| 18821/params.ts#user | 198 (186) | 60.3 (46.1) **0.30x** | 75.1 (69.7) **0.38x** |  | 72.2 (67.5) **0.36x** |
| 18821/params.ts#rss | 78,836 (78,244) | 21,886 (19,812) **0.28x** | 21,712 (20,740) **0.28x** |  | 21,886 (20,476) **0.28x** |
| 18821/newparams.ts | 194 (180) | 60.8 (52.5) **0.31x** | 75.4 (65.4) **0.35x** |  | 71.6 (64.7) **0.37x** |
| 18821/newparams.ts#wall | 187 (178) | 82.6 (80.8) **0.50x** | 97.8 (93.2) **0.52x** |  | 95.5 (94) **0.51x** |
| 18821/newparams.ts#user | 194 (180) | 60.8 (52.5) **0.31x** | 75.4 (65.4) **0.35x** |  | 71.6 (64.7) **0.37x** |
| 18821/newparams.ts#rss | 78,430 (77,856) | 21,712 (20,476) **0.28x** | 21,886 (20,740) **0.28x** |  | 21,712 (20,740) **0.28x** |
| 18821/headers.ts | 230 (215) | 61.2 (54) **0.27x** | 72.4 (62) **0.31x** |  | 65 (58.8) **0.26x** |
| 18821/headers.ts#wall | 213 (205) | 85.8 (81.9) **0.40x** | 95.5 (93.3) **0.46x** |  | 86.9 (84.2) **0.42x** |
| 18821/headers.ts#user | 230 (215) | 61.2 (54) **0.27x** | 72.4 (62) **0.31x** |  | 65 (58.8) **0.26x** |
| 18821/headers.ts#rss | 91,238 (90,552) | 21,712 (20,808) **0.24x** | 23,380 (23,312) **0.26x** |  | 21,712 (20,752) **0.24x** |
| 18821/inst-none.ts | 215 (203) | 73 (65.6) **0.34x** | 88 (79.2) **0.39x** |  | 73 (67.1) **0.34x** |
| 18821/inst-none.ts#wall | 201 (195) | 99.8 (93.8) **0.50x** | 112 (107) **0.54x** |  | 95.3 (93.5) **0.49x** |
| 18821/inst-none.ts#user | 215 (203) | 73 (65.6) **0.34x** | 88 (79.2) **0.39x** |  | 73 (67.1) **0.34x** |
| 18821/inst-none.ts#rss | 79,260 (78,864) | 21,886 (20,476) **0.28x** | 21,712 (20,124) **0.27x** |  | 21,712 (20,124) **0.28x** |
| 18821/inst-params.ts | 215 (205) | 96 (91.5) **0.43x** | 113 (107) **0.46x** |  | 97.6 (91.7) **0.45x** |
| 18821/inst-params.ts#wall | 201 (192) | 121 (119) **0.60x** | 138 (132) **0.64x** |  | 120 (118) **0.60x** |
| 18821/inst-params.ts#user | 215 (205) | 96 (91.5) **0.43x** | 113 (107) **0.46x** |  | 97.6 (91.7) **0.45x** |
| 18821/inst-params.ts#rss | 79,314 (78,336) | 21,712 (20,476) **0.27x** | 21,712 (20,740) **0.27x** |  | 21,712 (19,812) **0.27x** |
| 0/hello.js | 18.3 (12.5) | 0 (0) **0.00x** | 1.19 (0.83) **0.07x** |  | 0.405 (0) **0.00x** |
| 0/hello.js#wall | 25.9 (24.6) | 2.21 (1.69) **0.09x** | 3.8 (3.29) **0.16x** |  | 2.58 (1.64) **0.10x** |
| 0/hello.js#user | 18.3 (12.5) | 0 (0) **0.00x** | 1.19 (0.83) **0.07x** |  | 0.405 (0) **0.00x** |
| 0/hello.js#rss | 48,624 (48,500) | 21,712 (20,476) **0.45x** | 21,712 (20,476) **0.45x** |  | 21,712 (20,740) **0.45x** |

## Every case, arm64: ms, median (minimum) on the first runner; then the ratio to Node of the medians, median over 2 runners

| case | Node | main | facts off | old v0.5.1665 | before 12-29 fixes |
|---|---:|---:|---:|---:|---:|
| 14978/bench.ts#build | 16.4 (12.2) | 22.8 (16.2) **1.45x** | 24.8 (22.2) **1.61x** | 27.4 (22.9) **1.66x** |  |
| 14978/bench.ts#events | 216 (180) | 75.8 (59.8) **0.39x** | 95.6 (78.3) **0.47x** | 1,452 (1,346) **7.33x** |  |
| 14978/bench.ts#derive_sets | 21.1 (19.5) | 21.2 (20) **1.08x** | 49.8 (47.6) **2.60x** | 121 (111) **6.36x** |  |
| 14978/bench.ts#all | 258 (214) | 120 (101) **0.51x** | 176 (148) **0.71x** | 1,600 (1,481) **6.78x** |  |
| 14978/bench.ts#wall | 335 (279) | 169 (116) **0.53x** | 240 (196) **0.73x** | 1,642 (1,533) **5.38x** |  |
| 14978/bench.ts#user | 356 (323) | 109 (93.4) **0.34x** | 159 (138) **0.47x** | 1,562 (1,469) **4.73x** |  |
| 14978/bench.ts#rss | 110,880 (110,000) | 80,432 (80,096) **0.72x** | 86,688 (86,528) **0.78x** | 187,824 (187,424) **1.69x** |  |
| 14978/scaled.ts#build | 42.3 (39.1) | 31.5 (23.7) **0.70x** | 33.7 (29.4) **0.82x** | 36.8 (33.6) **0.89x** |  |
| 14978/scaled.ts#events | 644 (551) | 280 (186) **0.42x** | 298 (250) **0.48x** | 8,309 (7,119) **12.74x** |  |
| 14978/scaled.ts#derive_sets | 66.1 (59.4) | 85.8 (76.8) **1.27x** | 183 (170) **2.81x** | 559 (462) **8.33x** |  |
| 14978/scaled.ts#all | 761 (654) | 409 (291) **0.52x** | 522 (453) **0.70x** | 8,890 (7,624) **11.63x** |  |
| 14978/scaled.ts#wall | 835 (718) | 477 (346) **0.54x** | 579 (508) **0.71x** | 8,976 (7,699) **10.73x** |  |
| 14978/scaled.ts#user | 880 (769) | 384 (277) **0.43x** | 491 (437) **0.59x** | 8,663 (7,547) **9.95x** |  |
| 14978/scaled.ts#rss | 149,328 (147,968) | 107,472 (107,328) **0.66x** | 107,936 (107,760) **0.67x** | 409,752 (389,728) **2.53x** |  |
| 14978/scaled.ts#growth | 2.92, 10.87 | 3.11, 10.72 | 2.95, 8.89 | 5.03, 33.61 |  |
| 14976/bench.ts#read_dispatch | 128 (122) | 172 (168) **1.36x** | 222 (212) **1.78x** | 245 (229) **1.86x** |  |
| 14976/bench.ts#spread_reduce | 68.8 (63.3) | 64.7 (64) **0.95x** | 69 (64) **0.98x** | 588 (552) **8.55x** |  |
| 14976/bench.ts#enumerate | 9.85 (8.6) | 65 (63.3) **6.78x** | 68.6 (66.4) **6.88x** | 471 (435) **47.45x** |  |
| 14976/bench.ts#all | 204 (200) | 304 (295) **1.50x** | 363 (342) **1.77x** | 1,311 (1,231) **6.35x** |  |
| 14976/bench.ts#wall | 276 (267) | 366 (350) **1.32x** | 428 (395) **1.55x** | 1,375 (1,280) **4.92x** |  |
| 14976/bench.ts#user | 293 (275) | 304 (295) **1.07x** | 364 (343) **1.27x** | 1,322 (1,239) **4.56x** |  |
| 14976/bench.ts#rss | 88,448 (88,112) | 19,520 (19,488) **0.22x** | 20,144 (20,096) **0.23x** | 20,880 (20,864) **0.24x** |  |
| 14976/scaled.ts#read_dispatch | 264 (245) | 360 (336) **1.35x** | 451 (432) **1.70x** | 502 (458) **1.89x** |  |
| 14976/scaled.ts#spread_reduce | 140 (128) | 132 (119) **0.90x** | 130 (119) **0.91x** | 1,177 (1,127) **8.43x** |  |
| 14976/scaled.ts#enumerate | 18.9 (16.6) | 135 (123) **7.35x** | 144 (132) **7.65x** | 992 (897) **53.09x** |  |
| 14976/scaled.ts#all | 426 (390) | 628 (578) **1.46x** | 728 (688) **1.71x** | 2,670 (2,487) **6.31x** |  |
| 14976/scaled.ts#wall | 514 (456) | 676 (628) **1.33x** | 792 (746) **1.56x** | 2,768 (2,538) **5.47x** |  |
| 14976/scaled.ts#user | 527 (478) | 628 (578) **1.20x** | 723 (688) **1.41x** | 2,671 (2,491) **5.22x** |  |
| 14976/scaled.ts#rss | 88,424 (87,904) | 19,648 (19,584) **0.22x** | 20,192 (20,112) **0.23x** | 20,928 (20,880) **0.24x** |  |
| 14976/scaled.ts#growth | 1.98, 3.94 | 1.99, 3.98 | 2.01, 4.08 | 2.00, 4.02 |  |
| 14977/bench.ts#build_live | 107 (72.6) | 167 (151) **1.65x** | 148 (135) **1.46x** | 171 (158) **1.64x** |  |
| 14977/bench.ts#churn | 193 (125) | 569 (457) **3.27x** | 345 (303) **2.03x** | 372 (340) **2.14x** |  |
| 14977/bench.ts#all | 295 (219) | 747 (608) **2.74x** | 494 (443) **1.89x** | 541 (501) **2.00x** |  |
| 14977/bench.ts#wall | 384 (293) | 809 (662) **2.29x** | 554 (500) **1.62x** | 604 (559) **1.69x** |  |
| 14977/bench.ts#user | 482 (394) | 686 (570) **1.56x** | 456 (419) **1.07x** | 520 (492) **1.19x** |  |
| 14977/bench.ts#rss | 350,336 (345,216) | 254,096 (253,952) **0.72x** | 229,320 (228,784) **0.65x** | 209,968 (209,152) **0.60x** |  |
| 14977/scaled.ts#build_live | 110 (92.6) | 163 (130) **1.54x** | 159 (141) **1.53x** | 169 (153) **1.66x** |  |
| 14977/scaled.ts#churn | 460 (363) | 1,008 (884) **2.25x** | 819 (663) **1.89x** | 910 (771) **2.13x** |  |
| 14977/scaled.ts#all | 580 (458) | 1,173 (1,022) **2.10x** | 978 (808) **1.81x** | 1,088 (924) **2.03x** |  |
| 14977/scaled.ts#wall | 683 (542) | 1,231 (1,054) **1.88x** | 1,050 (870) **1.67x** | 1,134 (975) **1.81x** |  |
| 14977/scaled.ts#user | 1,023 (950) | 1,129 (996) **1.16x** | 896 (775) **0.97x** | 996 (885) **1.07x** |  |
| 14977/scaled.ts#rss | 395,080 (388,256) | 291,056 (289,424) **0.73x** | 282,800 (282,464) **0.72x** | 298,392 (298,032) **0.76x** |  |
| 14977/scaled.ts#growth | 1.98, 3.20 | 1.78, 2.90 | 1.76, 3.29 | 1.80, 3.17 |  |
| 14973/bench.ts:HEAP=view#utf8_encode | 47 (45.3) | 198 (192) **4.33x** | 232 (215) **5.03x** | 2,891 (2,722) **60.85x** |  |
| 14973/bench.ts:HEAP=view#all | 47 (45.3) | 198 (192) **4.33x** | 232 (215) **5.03x** | 2,891 (2,722) **60.85x** |  |
| 14973/bench.ts:HEAP=view#wall | 117 (107) | 258 (244) **2.22x** | 292 (261) **2.45x** | 2,903 (2,732) **24.49x** |  |
| 14973/bench.ts:HEAP=view#user | 121 (113) | 201 (195) **1.72x** | 235 (218) **2.01x** | 2,862 (2,716) **23.56x** |  |
| 14973/bench.ts:HEAP=view#rss | 83,472 (83,088) | 7,120 (7,120) **0.09x** | 8,872 (8,864) **0.11x** | 13,168 (13,152) **0.16x** |  |
| 14973/bench.ts:HEAP=owned#utf8_encode | 46.3 (45.2) | 171 (167) **3.86x** | 219 (190) **4.64x** | 2,791 (2,615) **60.71x** |  |
| 14973/bench.ts:HEAP=owned#all | 46.3 (45.2) | 171 (167) **3.86x** | 219 (190) **4.64x** | 2,791 (2,615) **60.71x** |  |
| 14973/bench.ts:HEAP=owned#wall | 114 (109) | 220 (173) **1.94x** | 263 (227) **2.30x** | 2,817 (2,653) **24.80x** |  |
| 14973/bench.ts:HEAP=owned#user | 119 (113) | 173 (170) **1.53x** | 225 (193) **1.85x** | 2,757 (2,611) **23.55x** |  |
| 14973/bench.ts:HEAP=owned#rss | 83,400 (83,136) | 7,184 (7,136) **0.09x** | 8,872 (8,848) **0.11x** | 13,184 (13,168) **0.16x** |  |
| 14973/scaled.ts#utf8_encode | 90.9 (89.4) | 417 (386) **4.66x** | 496 (432) **5.27x** | 5,591 (5,385) **62.62x** |  |
| 14973/scaled.ts#all | 90.9 (89.4) | 417 (386) **4.66x** | 496 (432) **5.27x** | 5,591 (5,385) **62.62x** |  |
| 14973/scaled.ts#wall | 156 (150) | 474 (446) **3.00x** | 555 (441) **3.36x** | 5,620 (5,425) **35.72x** |  |
| 14973/scaled.ts#user | 162 (149) | 417 (388) **2.61x** | 498 (434) **2.96x** | 5,568 (5,374) **34.80x** |  |
| 14973/scaled.ts#rss | 83,464 (83,232) | 7,384 (7,376) **0.09x** | 8,800 (8,800) **0.11x** | 13,168 (13,168) **0.16x** |  |
| 14973/scaled.ts#growth | 1.97, 3.90 | 2.00, 4.01 | 2.03, 4.05 | 2.01, 4.05 |  |
| 10513/bench.ts:any | 86.5 (83.2) | 148 (144) **1.77x** | 270 (265) **3.24x** | 344 (321) **3.95x** |  |
| 10513/bench.ts:any#wall | 178 (158) | 211 (178) **1.25x** | 374 (323) **2.21x** | 456 (394) **2.63x** |  |
| 10513/bench.ts:any#user | 178 (158) | 182 (175) **1.09x** | 324 (319) **1.93x** | 410 (389) **2.38x** |  |
| 10513/bench.ts:any#rss | 82,304 (81,968) | 7,440 (7,376) **0.09x** | 8,192 (8,160) **0.10x** | 7,312 (7,216) **0.09x** |  |
| 10513/bench.ts:any#growth | 2.00, 4.02 | 1.94, 3.79 | 1.99, 4.00 | 2.05, 4.07 |  |
| 10513/bench.ts:typed | 85.3 (84.5) | 114 (107) **1.37x** | 119 (115) **1.38x** | 118 (113) **1.36x** |  |
| 10513/bench.ts:typed#wall | 174 (165) | 188 (138) **1.10x** | 164 (146) **0.96x** | 178 (145) **1.04x** |  |
| 10513/bench.ts:typed#user | 174 (168) | 140 (133) **0.85x** | 144 (140) **0.84x** | 146 (140) **0.85x** |  |
| 10513/bench.ts:typed#rss | 82,320 (82,112) | 7,432 (7,376) **0.09x** | 8,208 (8,160) **0.10x** | 7,240 (7,216) **0.09x** |  |
| 10513/bench.ts:typed#growth | 2.00, 4.07 | 2.02, 4.01 | 2.01, 3.88 | 1.98, 3.93 |  |
| 10513/bench.ts:am1 | 554 (518) | 868 (781) **1.62x** | 1,085 (995) **2.01x** | 1,374 (1,311) **2.56x** |  |
| 10513/bench.ts:am1#wall | 743 (694) | 1,074 (948) **1.48x** | 1,345 (1,203) **1.87x** | 1,687 (1,618) **2.32x** |  |
| 10513/bench.ts:am1#user | 738 (690) | 1,025 (941) **1.43x** | 1,299 (1,197) **1.77x** | 1,659 (1,582) **2.27x** |  |
| 10513/bench.ts:am1#rss | 83,608 (83,296) | 7,464 (7,392) **0.09x** | 8,216 (8,208) **0.10x** | 7,344 (7,232) **0.09x** |  |
| 10513/bench.ts:am1#growth | 2.11, 4.10 | 2.01, 4.05 | 2.02, 4.44 | 1.96, 3.89 |  |
| 10513/small.ts:any | 89.8 (83.7) | 84.5 (83) **0.92x** | 293 (277) **3.12x** | 327 (325) **3.72x** |  |
| 10513/small.ts:any#wall | 178 (164) | 149 (113) **0.81x** | 387 (362) **2.06x** | 436 (429) **2.47x** |  |
| 10513/small.ts:any#user | 178 (168) | 104 (101) **0.59x** | 331 (317) **1.87x** | 398 (393) **2.35x** |  |
| 10513/small.ts:any#rss | 81,816 (81,680) | 5,168 (5,168) **0.06x** | 7,968 (7,968) **0.10x** | 5,248 (5,248) **0.06x** |  |
| 10513/small.ts:any#growth | 2.08, 4.19 | 2.10, 4.20 | 1.97, 3.79 | 2.01, 4.25 |  |
| 10513/untyped.ts:any | 42.5 (41.8) | 131 (125) **3.16x** | 145 (138) **3.43x** | 181 (164) **4.31x** |  |
| 10513/untyped.ts:any#wall | 128 (111) | 219 (184) **1.75x** | 225 (174) **1.88x** | 268 (207) **2.08x** |  |
| 10513/untyped.ts:any#user | 125 (110) | 159 (154) **1.34x** | 171 (161) **1.42x** | 227 (201) **1.90x** |  |
| 10513/untyped.ts:any#rss | 82,736 (82,464) | 7,824 (7,824) **0.09x** | 9,568 (9,472) **0.12x** | 7,528 (7,504) **0.09x** |  |
| 10513/untyped.ts:any#growth | 2.00, 5.33 | 2.19, 4.02 | 1.96, 4.00 | 2.16, 4.09 |  |
| 10513/untyped.ts:am1 | 282 (259) | 401 (389) **1.50x** | 532 (496) **1.90x** | 693 (658) **2.54x** |  |
| 10513/untyped.ts:am1#wall | 413 (374) | 506 (473) **1.30x** | 711 (600) **1.75x** | 856 (797) **2.15x** |  |
| 10513/untyped.ts:am1#user | 398 (378) | 482 (469) **1.27x** | 642 (594) **1.61x** | 828 (792) **2.14x** |  |
| 10513/untyped.ts:am1#rss | 83,912 (83,648) | 7,880 (7,840) **0.09x** | 9,600 (9,520) **0.11x** | 7,568 (7,520) **0.09x** |  |
| 10513/untyped.ts:am1#growth | 2.01, 4.10 | 1.74, 3.65 | 2.07, 4.15 | 2.00, 3.83 |  |
| 10496/bench.ts:literal8 | 12.2 (11) | 18.8 (17) **1.43x** | 26.1 (23.2) **2.09x** | 25 (22.9) **1.97x** |  |
| 10496/bench.ts:literal8#wall | 86.2 (74.4) | 35.2 (28.2) **0.47x** | 41.3 (32.6) **0.57x** | 52.8 (36.6) **0.55x** |  |
| 10496/bench.ts:literal8#user | 89.5 (74.9) | 25 (22.6) **0.28x** | 31.8 (29.2) **0.38x** | 34.8 (31.4) **0.41x** |  |
| 10496/bench.ts:literal8#rss | 90,360 (89,776) | 16,632 (16,608) **0.18x** | 18,304 (18,272) **0.20x** | 12,960 (12,944) **0.14x** |  |
| 10496/bench.ts:literal8#growth | 2.18, 4.07 | 1.96, 3.78 | 1.72, 3.45 | 1.69, 3.60 |  |
| 10496/bench.ts:overwrite8 | 5.71 (5.29) | 18.5 (18.2) **3.29x** | 22.9 (20.6) **4.23x** | 59.4 (58.3) **11.02x** |  |
| 10496/bench.ts:overwrite8#wall | 77.7 (68.3) | 36.8 (26.3) **0.45x** | 38.9 (28.9) **0.53x** | 82 (78) **1.09x** |  |
| 10496/bench.ts:overwrite8#user | 76.3 (73.4) | 24.9 (23.8) **0.32x** | 27.7 (26.1) **0.36x** | 76.1 (74.8) **1.01x** |  |
| 10496/bench.ts:overwrite8#rss | 82,232 (81,968) | 5,808 (5,808) **0.07x** | 8,104 (8,096) **0.10x** | 6,512 (6,416) **0.08x** |  |
| 10496/bench.ts:overwrite8#growth | 1.73, 3.37 | 2.05, 4.01 | 1.89, 3.99 | 2.08, 4.14 |  |
| 10496/bench.ts:add8 | 18.8 (16) | 155 (142) **8.39x** | 152 (146) **8.62x** | 390 (363) **20.53x** |  |
| 10496/bench.ts:add8#wall | 107 (82.6) | 209 (182) **2.01x** | 218 (181) **2.21x** | 479 (442) **4.63x** |  |
| 10496/bench.ts:add8#user | 102 (83) | 189 (172) **1.93x** | 182 (175) **1.88x** | 469 (439) **4.66x** |  |
| 10496/bench.ts:add8#rss | 95,888 (95,472) | 12,416 (12,320) **0.13x** | 14,248 (14,112) **0.17x** | 12,992 (12,976) **0.14x** |  |
| 10496/bench.ts:add8#growth | 1.80, 2.95 | 1.90, 3.87 | 1.89, 4.00 | 1.82, 3.74 |  |
| 10496/bench.ts:method_add8 | 14.4 (13.1) | 342 (308) **24.02x** | 336 (309) **24.15x** | 2,008 (1,777) **140.26x** |  |
| 10496/bench.ts:method_add8#wall | 95.1 (80.5) | 463 (380) **4.77x** | 421 (375) **4.56x** | 2,460 (2,176) **25.94x** |  |
| 10496/bench.ts:method_add8#user | 97.7 (86.1) | 424 (373) **4.24x** | 408 (372) **4.19x** | 2,397 (2,135) **24.39x** |  |
| 10496/bench.ts:method_add8#rss | 90,840 (89,920) | 13,536 (13,520) **0.15x** | 14,304 (14,272) **0.16x** | 45,040 (45,008) **0.50x** |  |
| 10496/bench.ts:method_add8#growth | 1.79, 4.50 | 2.08, 3.99 | 1.96, 4.19 | 2.14, 4.12 |  |
| 10496/bench.ts:default_param_add | 13 (12.7) | 711 (650) **56.61x** | 727 (663) **57.25x** | 1,257 (1,220) **103.48x** |  |
| 10496/bench.ts:default_param_add#wall | 85 (81.1) | 861 (786) **10.66x** | 881 (805) **10.60x** | 1,550 (1,480) **19.30x** |  |
| 10496/bench.ts:default_param_add#user | 85.8 (75.3) | 848 (782) **10.38x** | 861 (796) **10.42x** | 1,515 (1,473) **19.02x** |  |
| 10496/bench.ts:default_param_add#rss | 83,424 (83,312) | 12,136 (12,064) **0.17x** | 14,096 (13,952) **0.18x** | 12,640 (12,608) **0.15x** |  |
| 10496/bench.ts:default_param_add#growth | 1.97, 3.99 | 2.01, 4.17 | 2.07, 4.07 | 2.01, 4.02 |  |
| 10496/bench.ts:merge_forin | 36.4 (34) | 81.6 (80.2) **2.25x** | 84.5 (82.5) **2.39x** | 382 (367) **10.50x** |  |
| 10496/bench.ts:merge_forin#wall | 123 (105) | 135 (108) **1.12x** | 131 (111) **1.05x** | 489 (451) **4.07x** |  |
| 10496/bench.ts:merge_forin#user | 126 (110) | 104 (101) **0.87x** | 106 (103) **0.89x** | 465 (445) **3.90x** |  |
| 10496/bench.ts:merge_forin#rss | 86,576 (85,984) | 43,048 (43,008) **0.50x** | 43,976 (43,952) **0.51x** | 17,376 (17,344) **0.20x** |  |
| 10496/bench.ts:merge_forin#growth | 1.66, 3.23 | 1.95, 3.87 | 1.95, 3.84 | 2.06, 4.02 |  |
| 10496/escape.js:t1 | 30.6 (29.5) | 167 (155) **5.16x** | 175 (171) **5.47x** | 202 (199) **6.06x** |  |
| 10496/escape.js:t1#wall | 82.3 (72.4) | 240 (198) **2.99x** | 261 (238) **3.14x** | 284 (245) **3.38x** |  |
| 10496/escape.js:t1#user | 73 (68.3) | 203 (188) **2.80x** | 215 (199) **2.86x** | 247 (241) **3.32x** |  |
| 10496/escape.js:t1#rss | 58,424 (58,352) | 14,112 (12,032) **0.24x** | 15,936 (13,856) **0.27x** | 12,112 (12,096) **0.21x** |  |
| 10496/escape.js:t1#growth | 1.99, 4.01 | 1.99, 4.00 | 2.03, 3.92 | 2.01, 4.03 |  |
| 10496/escape.js:t4 | 33.9 (29.4) | 307 (303) **9.77x** | 343 (307) **10.04x** | 505 (484) **15.27x** |  |
| 10496/escape.js:t4#wall | 91.6 (71.9) | 424 (372) **5.12x** | 449 (374) **5.10x** | 641 (591) **7.45x** |  |
| 10496/escape.js:t4#user | 81.1 (68.6) | 372 (365) **5.06x** | 403 (370) **5.09x** | 610 (584) **7.88x** |  |
| 10496/escape.js:t4#rss | 58,552 (58,400) | 12,096 (12,048) **0.22x** | 14,960 (13,888) **0.26x** | 12,096 (12,096) **0.21x** |  |
| 10496/escape.js:t4#growth | 2.03, 3.99 | 1.99, 3.98 | 1.94, 3.84 | 1.91, 3.74 |  |
| 10511/bench.ts:destructure | 24.9 (24.5) | 22.2 (22.1) **0.93x** | 330 (324) **13.74x** | 244 (237) **10.16x** |  |
| 10511/bench.ts:destructure#wall | 106 (95.1) | 42.1 (31.7) **0.38x** | 414 (393) **4.33x** | 305 (300) **3.20x** |  |
| 10511/bench.ts:destructure#user | 105 (96.1) | 30.9 (28.8) **0.32x** | 401 (390) **4.21x** | 299 (296) **3.17x** |  |
| 10511/bench.ts:destructure#rss | 81,648 (81,440) | 7,568 (7,520) **0.09x** | 8,272 (8,256) **0.10x** | 9,056 (9,056) **0.11x** |  |
| 10511/bench.ts:destructure#growth | 2.02, 4.06 | 1.99, 3.98 | 1.89, 3.75 | 2.00, 4.01 |  |
| 10511/bench.ts:annotated | 24.8 (24) | 22.2 (22.1) **0.92x** | 341 (324) **14.06x** | 257 (242) **10.38x** |  |
| 10511/bench.ts:annotated#wall | 104 (93.2) | 41.8 (31.5) **0.42x** | 433 (393) **4.34x** | 327 (299) **3.24x** |  |
| 10511/bench.ts:annotated#user | 101 (93.8) | 30.9 (28.8) **0.32x** | 412 (390) **4.28x** | 315 (296) **3.21x** |  |
| 10511/bench.ts:annotated#rss | 81,680 (81,376) | 7,600 (7,520) **0.09x** | 8,304 (8,256) **0.10x** | 9,056 (9,056) **0.11x** |  |
| 10511/bench.ts:annotated#growth | 2.04, 4.09 | 2.02, 4.00 | 2.04, 4.09 | 1.96, 4.01 |  |
| 10511/bench.ts:or0 | 25.3 (24.2) | 22.6 (22.1) **0.85x** | 23.8 (22.5) **0.93x** | 23.3 (22.7) **0.89x** |  |
| 10511/bench.ts:or0#wall | 98.7 (91.7) | 50.2 (32.2) **0.43x** | 34.3 (31.1) **0.35x** | 44.4 (35) **0.51x** |  |
| 10511/bench.ts:or0#user | 99.3 (92.2) | 29.8 (28.8) **0.29x** | 30.1 (28.6) **0.31x** | 35.2 (32.3) **0.35x** |  |
| 10511/bench.ts:or0#rss | 81,496 (81,360) | 7,568 (7,520) **0.09x** | 8,304 (8,272) **0.10x** | 9,040 (9,040) **0.11x** |  |
| 10511/bench.ts:or0#growth | 2.01, 3.59 | 2.03, 4.09 | 1.93, 3.94 | 1.94, 3.99 |  |
| 10511/bench.ts:prop | 34.1 (33.6) | 137 (130) **3.96x** | 600 (585) **17.46x** | 755 (692) **21.58x** |  |
| 10511/bench.ts:prop#wall | 119 (104) | 175 (161) **1.62x** | 735 (708) **6.31x** | 945 (841) **7.94x** |  |
| 10511/bench.ts:prop#user | 114 (107) | 167 (158) **1.48x** | 722 (701) **6.44x** | 905 (835) **7.94x** |  |
| 10511/bench.ts:prop#rss | 82,800 (82,560) | 7,504 (7,424) **0.09x** | 8,304 (8,256) **0.10x** | 9,024 (9,024) **0.11x** |  |
| 10511/bench.ts:prop#growth | 2.00, 4.01 | 2.08, 3.85 | 2.12, 3.97 | 2.00, 4.03 |  |
| 10511/bench.ts:bigmask | 81.3 (80.1) | 223 (216) **2.67x** | 216 (209) **2.64x** | 271 (263) **3.28x** |  |
| 10511/bench.ts:bigmask#wall | 168 (160) | 280 (270) **1.63x** | 308 (260) **1.73x** | 355 (327) **2.02x** |  |
| 10511/bench.ts:bigmask#user | 166 (163) | 272 (262) **1.59x** | 259 (252) **1.55x** | 331 (321) **1.96x** |  |
| 10511/bench.ts:bigmask#rss | 83,080 (82,656) | 7,520 (7,488) **0.09x** | 8,336 (8,288) **0.10x** | 9,040 (9,040) **0.11x** |  |
| 10511/bench.ts:bigmask#growth | 2.09, 4.03 | 2.01, 3.92 | 2.16, 4.65 | 2.05, 3.73 |  |
| 10511/bench.ts:bigarith | 145 (144) | 204 (202) **1.39x** | 226 (207) **1.46x** | 283 (257) **1.85x** |  |
| 10511/bench.ts:bigarith#wall | 256 (236) | 258 (248) **1.04x** | 295 (259) **1.11x** | 376 (327) **1.38x** |  |
| 10511/bench.ts:bigarith#user | 250 (239) | 246 (245) **1.00x** | 274 (250) **1.05x** | 344 (316) **1.34x** |  |
| 10511/bench.ts:bigarith#rss | 83,384 (82,800) | 7,536 (7,456) **0.09x** | 8,304 (8,304) **0.10x** | 9,080 (9,040) **0.11x** |  |
| 10511/bench.ts:bigarith#growth | 2.07, 4.12 | 2.03, 4.08 | 2.13, 4.00 | 1.92, 3.78 |  |
| 10511/untyped.ts:prop | 16.9 (16.8) | 234 (224) **13.85x** | 305 (284) **18.19x** | 355 (345) **20.98x** |  |
| 10511/untyped.ts:prop#wall | 102 (83.7) | 323 (277) **3.28x** | 426 (365) **4.32x** | 462 (428) **4.64x** |  |
| 10511/untyped.ts:prop#user | 94.1 (86.4) | 283 (271) **3.10x** | 362 (337) **4.04x** | 435 (420) **4.79x** |  |
| 10511/untyped.ts:prop#rss | 83,080 (82,928) | 7,776 (7,728) **0.09x** | 9,568 (9,536) **0.12x** | 9,808 (9,792) **0.12x** |  |
| 10511/untyped.ts:prop#growth | 2.05, 4.26 | 1.99, 3.85 | 1.93, 3.80 | 2.00, 3.99 |  |
| 10511/untyped.ts:bigmask | 41 (40.6) | 114 (111) **2.70x** | 217 (199) **5.18x** | 207 (199) **5.12x** |  |
| 10511/untyped.ts:bigmask#wall | 121 (113) | 200 (173) **1.56x** | 298 (243) **2.37x** | 301 (264) **2.40x** |  |
| 10511/untyped.ts:bigmask#user | 120 (115) | 139 (136) **1.12x** | 256 (240) **2.08x** | 255 (246) **2.12x** |  |
| 10511/untyped.ts:bigmask#rss | 83,400 (82,960) | 7,744 (7,744) **0.09x** | 9,600 (9,568) **0.12x** | 9,808 (9,760) **0.12x** |  |
| 10511/untyped.ts:bigmask#growth | 1.98, 3.82 | 2.03, 4.05 | 1.99, 4.16 | 2.11, 4.22 |  |
| 10505/dyn.ts:fnproto_any | 99.3 (97.1) | 42.9 (40.2) **0.41x** | 484 (464) **4.79x** | 604 (556) **6.11x** |  |
| 10505/dyn.ts:fnproto_any#wall | 184 (181) | 63.1 (52.9) **0.33x** | 603 (563) **3.20x** | 742 (681) **3.95x** |  |
| 10505/dyn.ts:fnproto_any#user | 186 (175) | 53.8 (50.4) **0.27x** | 591 (558) **3.07x** | 733 (677) **3.91x** |  |
| 10505/dyn.ts:fnproto_any#rss | 83,504 (83,024) | 7,840 (7,808) **0.09x** | 8,208 (8,176) **0.10x** | 11,440 (11,392) **0.14x** |  |
| 10505/dyn.ts:fnproto_any#growth | 2.04, 4.06 | 2.00, 4.10 | 2.00, 3.95 | 2.05, 4.11 |  |
| 10505/dyn.ts:fn_direct | 101 (97.2) | 40.9 (40.2) **0.42x** | 241 (236) **2.39x** | 176 (175) **1.75x** |  |
| 10505/dyn.ts:fn_direct#wall | 196 (178) | 64.9 (56.9) **0.33x** | 305 (291) **1.53x** | 235 (221) **1.17x** |  |
| 10505/dyn.ts:fn_direct#user | 194 (183) | 54.5 (50.6) **0.29x** | 291 (286) **1.53x** | 222 (217) **1.16x** |  |
| 10505/dyn.ts:fn_direct#rss | 83,256 (82,656) | 7,872 (7,808) **0.09x** | 8,168 (8,144) **0.10x** | 11,448 (11,376) **0.14x** |  |
| 10505/dyn.ts:fn_direct#growth | 2.03, 4.41 | 2.09, 4.13 | 2.04, 3.96 | 1.99, 4.05 |  |
| 10505/dyn.ts:hasown_call | 55 (53.7) | 49.2 (48.3) **0.90x** | 155 (141) **2.92x** | 293 (285) **5.42x** |  |
| 10505/dyn.ts:hasown_call#wall | 136 (126) | 77.7 (63.6) **0.54x** | 219 (179) **1.61x** | 404 (352) **2.91x** |  |
| 10505/dyn.ts:hasown_call#user | 134 (126) | 63.3 (60.5) **0.46x** | 190 (173) **1.46x** | 360 (348) **2.68x** |  |
| 10505/dyn.ts:hasown_call#rss | 81,408 (81,296) | 7,856 (7,808) **0.10x** | 8,208 (8,160) **0.10x** | 11,456 (11,408) **0.14x** |  |
| 10505/dyn.ts:hasown_call#growth | 2.02, 4.07 | 2.03, 4.17 | 2.05, 4.09 | 2.04, 4.07 |  |
| 10505/dyn.ts:hasown_method | 41.2 (40.7) | 50.3 (49.2) **1.15x** | 167 (157) **3.97x** | 203 (199) **4.81x** |  |
| 10505/dyn.ts:hasown_method#wall | 120 (111) | 72.3 (64.3) **0.59x** | 221 (194) **1.86x** | 284 (250) **2.23x** |  |
| 10505/dyn.ts:hasown_method#user | 119 (115) | 64.5 (61.3) **0.52x** | 206 (191) **1.68x** | 253 (246) **2.14x** |  |
| 10505/dyn.ts:hasown_method#rss | 81,376 (81,120) | 7,872 (7,808) **0.10x** | 8,192 (8,160) **0.10x** | 11,440 (11,392) **0.14x** |  |
| 10505/dyn.ts:hasown_method#growth | 1.99, 4.13 | 1.95, 4.05 | 2.22, 3.57 | 1.99, 4.08 |  |
| 10505/dyn.ts:fn_call | 40.1 (39.7) | 48.3 (45.8) **1.15x** | 52 (48.9) **1.27x** | 116 (116) **3.00x** |  |
| 10505/dyn.ts:fn_call#wall | 124 (112) | 69.4 (60.7) **0.56x** | 75.3 (67.8) **0.63x** | 157 (151) **1.36x** |  |
| 10505/dyn.ts:fn_call#user | 124 (117) | 61.1 (57.2) **0.50x** | 66 (60.8) **0.54x** | 148 (146) **1.32x** |  |
| 10505/dyn.ts:fn_call#rss | 82,848 (82,576) | 7,880 (7,840) **0.10x** | 8,224 (8,176) **0.10x** | 11,464 (11,456) **0.14x** |  |
| 10505/dyn.ts:fn_call#growth | 2.09, 4.12 | 1.99, 3.94 | 1.96, 3.78 | 2.20, 4.36 |  |
| 10505/dyn.ts:push_any | 53.7 (51.8) | 140 (136) **2.48x** | 612 (571) **10.97x** | 1,894 (1,786) **33.53x** |  |
| 10505/dyn.ts:push_any#wall | 141 (125) | 205 (169) **1.37x** | 753 (691) **5.31x** | 2,270 (2,149) **15.78x** |  |
| 10505/dyn.ts:push_any#user | 135 (128) | 172 (166) **1.23x** | 742 (687) **5.34x** | 2,251 (2,143) **16.09x** |  |
| 10505/dyn.ts:push_any#rss | 83,472 (83,232) | 7,880 (7,824) **0.09x** | 8,320 (8,272) **0.10x** | 11,464 (11,424) **0.14x** |  |
| 10505/dyn.ts:push_any#growth | 1.85, 3.67 | 1.97, 4.30 | 2.06, 4.41 | 2.05, 4.03 |  |
| 10505/dyn.ts:push_typed | 53.5 (51.9) | 37.5 (36.4) **0.69x** | 52.6 (46.3) **0.92x** | 49.5 (48.7) **0.91x** |  |
| 10505/dyn.ts:push_typed#wall | 147 (126) | 58.9 (48.4) **0.41x** | 73.9 (60.5) **0.52x** | 83.9 (68.9) **0.59x** |  |
| 10505/dyn.ts:push_typed#user | 146 (128) | 49.2 (45.8) **0.35x** | 65 (57.7) **0.45x** | 70.4 (65.5) **0.50x** |  |
| 10505/dyn.ts:push_typed#rss | 83,448 (83,264) | 7,840 (7,808) **0.09x** | 8,224 (8,176) **0.10x** | 11,424 (11,376) **0.14x** |  |
| 10505/dyn.ts:push_typed#growth | 1.98, 4.02 | 2.01, 4.01 | 1.99, 3.97 | 2.05, 4.09 |  |
| 10505/untyped.ts:fnproto_any | 19.9 (19.4) | 95.7 (89.6) **4.61x** | 101 (94.5) **5.00x** | 123 (113) **6.02x** |  |
| 10505/untyped.ts:fnproto_any#wall | 102 (86.3) | 168 (114) **1.56x** | 139 (118) **1.42x** | 183 (147) **1.79x** |  |
| 10505/untyped.ts:fnproto_any#user | 91.8 (86.6) | 122 (110) **1.27x** | 125 (115) **1.34x** | 164 (144) **1.72x** |  |
| 10505/untyped.ts:fnproto_any#rss | 83,240 (82,880) | 8,112 (8,080) **0.10x** | 9,232 (9,200) **0.11x** | 12,064 (12,000) **0.15x** |  |
| 10505/untyped.ts:fnproto_any#growth | 1.98, 3.98 | 2.02, 3.90 | 1.98, 3.90 | 1.76, 3.58 |  |
| 10505/untyped.ts:hasown_call | 62 (53.7) | 104 (101) **1.75x** | 154 (146) **2.64x** | 296 (282) **4.94x** |  |
| 10505/untyped.ts:hasown_call#wall | 158 (129) | 159 (127) **1.03x** | 225 (181) **1.44x** | 409 (361) **2.73x** |  |
| 10505/untyped.ts:hasown_call#user | 151 (131) | 129 (124) **0.91x** | 194 (177) **1.36x** | 366 (350) **2.55x** |  |
| 10505/untyped.ts:hasown_call#rss | 81,920 (81,632) | 8,096 (8,064) **0.10x** | 9,288 (9,248) **0.11x** | 12,072 (12,000) **0.15x** |  |
| 10505/untyped.ts:hasown_call#growth | 1.92, 3.61 | 1.96, 4.02 | 2.04, 4.01 | 2.11, 4.24 |  |
| 10505/untyped.ts:hasown_method | 42.6 (41.8) | 219 (205) **4.98x** | 160 (158) **3.79x** | 209 (199) **4.86x** |  |
| 10505/untyped.ts:hasown_method#wall | 122 (112) | 282 (254) **2.27x** | 232 (194) **1.89x** | 312 (252) **2.42x** |  |
| 10505/untyped.ts:hasown_method#user | 121 (109) | 270 (247) **2.09x** | 193 (191) **1.57x** | 262 (248) **2.07x** |  |
| 10505/untyped.ts:hasown_method#rss | 81,728 (81,520) | 8,128 (8,064) **0.10x** | 9,264 (9,216) **0.11x** | 12,056 (11,984) **0.15x** |  |
| 10505/untyped.ts:hasown_method#growth | 1.98, 4.11 | 1.85, 3.82 | 1.98, 3.83 | 2.06, 4.05 |  |
| 10505/untyped.ts:fn_call | 40.3 (39.7) | 50.4 (49.1) **1.19x** | 51.1 (49.6) **1.23x** | 122 (115) **2.81x** |  |
| 10505/untyped.ts:fn_call#wall | 119 (113) | 72.9 (66.7) **0.59x** | 73.7 (64.6) **0.58x** | 170 (155) **1.41x** |  |
| 10505/untyped.ts:fn_call#user | 120 (117) | 64.2 (61.4) **0.53x** | 65.4 (61.8) **0.54x** | 157 (146) **1.26x** |  |
| 10505/untyped.ts:fn_call#rss | 83,552 (82,880) | 8,144 (8,080) **0.10x** | 9,232 (9,200) **0.11x** | 12,136 (12,000) **0.15x** |  |
| 10505/untyped.ts:fn_call#growth | 2.02, 4.06 | 1.99, 3.98 | 1.95, 3.86 | 2.02, 4.27 |  |
| 10505/untyped.ts:push_any | 53.8 (50.9) | 496 (454) **8.84x** | 488 (457) **8.83x** | 574 (518) **10.18x** |  |
| 10505/untyped.ts:push_any#wall | 142 (126) | 636 (552) **4.35x** | 616 (556) **4.35x** | 726 (633) **4.99x** |  |
| 10505/untyped.ts:push_any#user | 136 (129) | 618 (547) **4.31x** | 581 (550) **4.22x** | 691 (628) **4.88x** |  |
| 10505/untyped.ts:push_any#rss | 83,848 (83,616) | 8,256 (8,192) **0.10x** | 9,344 (9,232) **0.11x** | 12,080 (12,016) **0.14x** |  |
| 10505/untyped.ts:push_any#growth | 2.00, 4.02 | 1.92, 3.72 | 2.02, 4.00 | 2.05, 4.43 |  |
| 10527/bench.ts:buffer | 74.1 (70) | 436 (404) **6.27x** | 433 (418) **6.48x** | 725 (690) **10.71x** |  |
| 10527/bench.ts:buffer#wall | 170 (147) | 570 (504) **3.66x** | 583 (521) **3.73x** | 905 (846) **6.07x** |  |
| 10527/bench.ts:buffer#user | 164 (153) | 517 (486) **3.44x** | 517 (506) **3.55x** | 876 (835) **5.90x** |  |
| 10527/bench.ts:buffer#rss | 83,848 (83,424) | 36,736 (36,672) **0.44x** | 36,976 (36,944) **0.44x** | 59,624 (59,568) **0.71x** |  |
| 10527/bench.ts:buffer#growth | 2.28, 4.20 | 2.05, 4.14 | 1.99, 4.04 | 2.05, 3.97 |  |
| 10527/bench.ts:object | 16.1 (15.3) | 21.9 (20.9) **1.38x** | 26.6 (22.5) **1.68x** | 117 (109) **7.37x** |  |
| 10527/bench.ts:object#wall | 86.3 (76.8) | 63.8 (35.5) **0.81x** | 85.8 (38.8) **0.97x** | 184 (147) **2.11x** |  |
| 10527/bench.ts:object#user | 90.9 (76.1) | 29.4 (28.1) **0.34x** | 33 (30.6) **0.37x** | 148 (142) **1.70x** |  |
| 10527/bench.ts:object#rss | 83,616 (83,472) | 17,688 (13,552) **0.21x** | 18,528 (14,400) **0.22x** | 13,952 (13,936) **0.17x** |  |
| 10527/bench.ts:object#growth | 2.23, 4.02 | 1.75, 3.51 | 1.74, 3.31 | 1.62, 2.91 |  |
| 10527/bench.ts:forin | 108 (103) | 624 (592) **6.10x** | 634 (591) **6.13x** | 1,146 (1,039) **11.32x** |  |
| 10527/bench.ts:forin#wall | 200 (189) | 810 (723) **4.22x** | 820 (732) **4.22x** | 1,398 (1,309) **7.50x** |  |
| 10527/bench.ts:forin#user | 204 (196) | 747 (714) **3.92x** | 758 (713) **3.91x** | 1,355 (1,261) **7.18x** |  |
| 10527/bench.ts:forin#rss | 83,752 (83,568) | 40,400 (40,384) **0.48x** | 40,496 (40,480) **0.48x** | 53,960 (53,920) **0.64x** |  |
| 10527/bench.ts:forin#growth | 2.04, 3.87 | 2.02, 3.98 | 1.93, 3.84 | 2.05, 4.31 |  |
| 10515/bench.ts:u8 | 33.2 (31.2) | 12.5 (9.9) **0.35x** | 13.4 (11) **0.41x** | 12 (9.9) **0.36x** |  |
| 10515/bench.ts:u8#wall | 117 (101) | 26.2 (17.4) **0.28x** | 26.6 (19.1) **0.25x** | 40.1 (21.9) **0.29x** |  |
| 10515/bench.ts:u8#user | 126 (116) | 19.6 (14.8) **0.15x** | 20.2 (15.8) **0.17x** | 20.3 (18.6) **0.16x** |  |
| 10515/bench.ts:u8#rss | 83,592 (83,280) | 8,000 (7,920) **0.10x** | 8,816 (8,784) **0.11x** | 6,072 (6,032) **0.07x** |  |
| 10515/bench.ts:u8#growth | 2.22, 4.16 | 1.56, 3.23 | 1.94, 4.15 | 1.64, 3.85 |  |
| 10515/bench.ts:buffer | 33.3 (32.2) | 181 (177) **5.64x** | 243 (214) **7.29x** | 196 (168) **5.67x** |  |
| 10515/bench.ts:buffer#wall | 122 (106) | 248 (220) **2.15x** | 322 (286) **2.64x** | 267 (216) **2.10x** |  |
| 10515/bench.ts:buffer#user | 126 (118) | 226 (216) **1.84x** | 294 (270) **2.35x** | 243 (210) **1.87x** |  |
| 10515/bench.ts:buffer#rss | 83,648 (83,168) | 8,016 (7,936) **0.10x** | 8,832 (8,800) **0.11x** | 6,128 (6,048) **0.07x** |  |
| 10515/bench.ts:buffer#growth | 2.27, 4.26 | 2.00, 3.92 | 1.40, 4.14 | 2.20, 4.04 |  |
| 10515/bench.ts:nanoid | 34.8 (32.1) | 295 (285) **8.81x** | 559 (381) **15.65x** | 421 (386) **12.18x** |  |
| 10515/bench.ts:nanoid#wall | 127 (100) | 368 (350) **3.33x** | 718 (521) **5.60x** | 546 (483) **4.33x** |  |
| 10515/bench.ts:nanoid#user | 126 (105) | 359 (347) **2.98x** | 667 (449) **5.22x** | 514 (460) **4.07x** |  |
| 10515/bench.ts:nanoid#rss | 83,808 (83,248) | 8,016 (7,936) **0.10x** | 8,832 (8,816) **0.11x** | 6,128 (6,048) **0.07x** |  |
| 10515/bench.ts:nanoid#growth | 2.45, 4.60 | 2.09, 4.52 | 1.99, 4.06 | 2.07, 4.53 |  |
| 10515/bench.ts:u8any | 36.5 (32.6) | 383 (365) **10.57x** | 577 (484) **14.85x** | 347 (337) **9.83x** |  |
| 10515/bench.ts:u8any#wall | 126 (104) | 491 (453) **4.01x** | 710 (589) **5.47x** | 434 (414) **3.70x** |  |
| 10515/bench.ts:u8any#user | 131 (115) | 468 (441) **3.63x** | 702 (584) **5.08x** | 419 (409) **3.37x** |  |
| 10515/bench.ts:u8any#rss | 83,640 (83,344) | 8,000 (7,920) **0.10x** | 8,816 (8,784) **0.11x** | 6,224 (6,176) **0.07x** |  |
| 10515/bench.ts:u8any#growth | 2.23, 4.06 | 1.97, 4.06 | 1.91, 3.84 | 1.98, 3.81 |  |
| 10515/bench.ts:u16 | 31.2 (30) | 10.5 (10.2) **0.33x** | 11.4 (11) **0.36x** | 10.4 (10.2) **0.32x** |  |
| 10515/bench.ts:u16#wall | 110 (101) | 21.2 (18.7) **0.20x** | 25.6 (18.9) **0.34x** | 26.4 (20.4) **0.22x** |  |
| 10515/bench.ts:u16#user | 118 (111) | 16.3 (15.2) **0.14x** | 17.4 (16) **0.15x** | 18.3 (17.3) **0.15x** |  |
| 10515/bench.ts:u16#rss | 83,560 (83,072) | 8,184 (8,112) **0.10x** | 8,992 (8,976) **0.11x** | 6,304 (6,224) **0.08x** |  |
| 10515/bench.ts:u16#growth | 2.31, 4.25 | 2.08, 4.04 | 1.58, 3.07 | 2.00, 3.96 |  |
| 10515/bench.ts:u16any | 30.6 (29.6) | 269 (254) **8.78x** | 492 (412) **16.23x** | 356 (345) **11.44x** |  |
| 10515/bench.ts:u16any#wall | 108 (93.7) | 352 (311) **3.38x** | 649 (498) **6.22x** | 469 (426) **4.42x** |  |
| 10515/bench.ts:u16any#user | 119 (99.2) | 326 (308) **2.96x** | 594 (487) **5.46x** | 437 (419) **3.86x** |  |
| 10515/bench.ts:u16any#rss | 83,440 (82,768) | 8,192 (8,112) **0.10x** | 9,008 (8,976) **0.11x** | 6,448 (6,368) **0.08x** |  |
| 10515/bench.ts:u16any#growth | 2.35, 4.35 | 1.94, 3.96 | 2.16, 3.36 | 2.00, 4.02 |  |
| 10515/untyped.ts:u8any | 53.3 (52.6) | 415 (383) **7.55x** | 595 (513) **10.35x** | 349 (335) **6.49x** |  |
| 10515/untyped.ts:u8any#wall | 134 (128) | 513 (470) **3.70x** | 770 (643) **5.23x** | 463 (425) **3.38x** |  |
| 10515/untyped.ts:u8any#user | 147 (138) | 498 (464) **3.40x** | 708 (606) **4.67x** | 424 (407) **2.95x** |  |
| 10515/untyped.ts:u8any#rss | 84,152 (83,584) | 8,256 (8,208) **0.10x** | 9,824 (9,760) **0.12x** | 6,896 (6,880) **0.08x** |  |
| 10515/untyped.ts:u8any#growth | 2.66, 4.65 | 2.06, 4.19 | 2.00, 4.43 | 2.15, 4.17 |  |
| 10515/untyped.ts:u16any | 52 (50.9) | 378 (365) **7.35x** | 582 (511) **10.66x** | 348 (338) **6.73x** |  |
| 10515/untyped.ts:u16any#wall | 133 (120) | 511 (463) **3.74x** | 749 (640) **5.19x** | 448 (423) **3.31x** |  |
| 10515/untyped.ts:u16any#user | 145 (123) | 457 (452) **3.31x** | 696 (609) **4.75x** | 426 (417) **3.03x** |  |
| 10515/untyped.ts:u16any#rss | 83,936 (83,424) | 8,384 (8,384) **0.10x** | 10,000 (9,952) **0.12x** | 7,152 (7,072) **0.09x** |  |
| 10515/untyped.ts:u16any#growth | 2.82, 2.24 | 2.01, 4.11 | 1.84, 4.43 | 1.96, 4.17 |  |
| 10515/untyped.ts:nanoid | 55.1 (53) | 288 (275) **5.30x** | 613 (411) **9.89x** | 493 (305) **7.67x** |  |
| 10515/untyped.ts:nanoid#wall | 151 (128) | 399 (340) **2.72x** | 770 (544) **4.78x** | 596 (439) **3.64x** |  |
| 10515/untyped.ts:nanoid#user | 161 (131) | 347 (333) **2.36x** | 726 (496) **4.23x** | 590 (378) **3.30x** |  |
| 10515/untyped.ts:nanoid#rss | 84,072 (83,776) | 8,240 (8,208) **0.10x** | 9,816 (9,776) **0.12x** | 6,880 (6,864) **0.08x** |  |
| 10515/untyped.ts:nanoid#growth | 2.81, 5.30 | 2.17, 4.54 | 1.64, 2.99 | 1.75, 3.63 |  |
| 10501/bench.ts:public | 24.3 (23.9) | 76.8 (74.5) **3.06x** | 173 (170) **6.78x** | 118 (112) **4.94x** |  |
| 10501/bench.ts:public#wall | 99.7 (93.8) | 150 (96.1) **1.30x** | 218 (210) **2.20x** | 172 (144) **1.68x** |  |
| 10501/bench.ts:public#user | 99.7 (96.6) | 96 (93.3) **0.93x** | 213 (207) **2.02x** | 154 (140) **1.55x** |  |
| 10501/bench.ts:public#rss | 81,680 (81,488) | 7,696 (7,696) **0.09x** | 8,496 (8,496) **0.10x** | 9,008 (8,992) **0.11x** |  |
| 10501/bench.ts:public#growth | 1.97, 3.99 | 2.00, 4.06 | 1.97, 4.39 | 2.09, 4.13 |  |
| 10501/bench.ts:private | 24 (23.8) | 144 (133) **5.86x** | 488 (458) **20.08x** | 1,647 (1,583) **69.98x** |  |
| 10501/bench.ts:private#wall | 97.2 (91.7) | 194 (164) **2.08x** | 620 (563) **6.32x** | 2,017 (1,911) **21.34x** |  |
| 10501/bench.ts:private#user | 99.1 (91.5) | 177 (162) **1.78x** | 591 (548) **5.97x** | 1,970 (1,904) **20.81x** |  |
| 10501/bench.ts:private#rss | 81,792 (81,520) | 7,696 (7,696) **0.09x** | 8,552 (8,528) **0.10x** | 9,056 (9,056) **0.11x** |  |
| 10501/bench.ts:private#growth | 1.66, 3.20 | 2.09, 3.81 | 1.98, 4.02 | 1.97, 3.77 |  |
| 10501/bench.ts:private_field_rw | 20.4 (20.1) | 188 (185) **9.01x** | 187 (185) **9.35x** | 5,222 (4,801) **254.00x** |  |
| 10501/bench.ts:private_field_rw#wall | 92.7 (88.1) | 280 (229) **2.91x** | 266 (227) **2.92x** | 6,300 (5,809) **66.95x** |  |
| 10501/bench.ts:private_field_rw#user | 94.5 (86.4) | 227 (225) **2.40x** | 235 (223) **2.52x** | 6,251 (5,770) **66.30x** |  |
| 10501/bench.ts:private_field_rw#rss | 81,800 (81,648) | 7,728 (7,728) **0.09x** | 8,528 (8,528) **0.10x** | 9,008 (9,008) **0.11x** |  |
| 10501/bench.ts:private_field_rw#growth | 2.09, 4.18 | 1.99, 4.04 | 2.01, 4.04 | 1.92, 4.09 |  |
| 10501/bench.ts:private_method_call | 20.2 (19.5) | 160 (152) **7.50x** | 401 (400) **19.84x** | 1,706 (1,488) **81.07x** |  |
| 10501/bench.ts:private_method_call#wall | 89.4 (81.2) | 205 (187) **2.27x** | 534 (489) **5.86x** | 2,024 (1,799) **22.05x** |  |
| 10501/bench.ts:private_method_call#user | 92.2 (80) | 194 (184) **2.04x** | 483 (478) **5.37x** | 1,951 (1,790) **21.29x** |  |
| 10501/bench.ts:private_method_call#rss | 81,920 (81,696) | 7,712 (7,712) **0.09x** | 8,560 (8,528) **0.10x** | 9,088 (9,040) **0.11x** |  |
| 10501/bench.ts:private_method_call#growth | 1.98, 3.94 | 2.02, 4.03 | 2.00, 4.02 | 2.12, 4.20 |  |
| 10495/bench.ts:own3 | 35.7 (35.3) | 49.3 (47.2) **1.45x** | 65.1 (62.7) **1.80x** | 65.7 (64.7) **1.87x** |  |
| 10495/bench.ts:own3#wall | 111 (106) | 72.2 (63.6) **0.65x** | 86.9 (80.1) **0.82x** | 94.2 (88.6) **0.88x** |  |
| 10495/bench.ts:own3#user | 113 (104) | 61.6 (58.9) **0.59x** | 81 (77) **0.70x** | 85.6 (83.6) **0.78x** |  |
| 10495/bench.ts:own3#rss | 82,024 (81,760) | 7,760 (7,680) **0.09x** | 8,488 (8,464) **0.10x** | 9,120 (9,120) **0.11x** |  |
| 10495/bench.ts:own3#growth | 2.03, 4.01 | 2.01, 3.96 | 1.86, 3.74 | 1.99, 4.00 |  |
| 10495/bench.ts:absent3 | 9.15 (9.05) | 310 (307) **35.79x** | 360 (320) **38.69x** | 679 (668) **74.14x** |  |
| 10495/bench.ts:absent3#wall | 80.9 (73.8) | 389 (375) **5.03x** | 462 (392) **5.58x** | 840 (810) **10.13x** |  |
| 10495/bench.ts:absent3#user | 81.1 (72.1) | 374 (370) **5.04x** | 428 (388) **5.39x** | 820 (806) **10.39x** |  |
| 10495/bench.ts:absent3#rss | 81,840 (81,744) | 7,776 (7,696) **0.09x** | 8,496 (8,464) **0.10x** | 9,088 (9,088) **0.11x** |  |
| 10495/bench.ts:absent3#growth | 2.01, 4.02 | 2.14, 4.00 | 2.00, 4.04 | 2.00, 4.00 |  |
| 10495/bench.ts:literal_absent3 | 32.1 (30.9) | 150 (148) **5.05x** | 296 (264) **9.18x** | 352 (319) **11.24x** |  |
| 10495/bench.ts:literal_absent3#wall | 110 (102) | 189 (185) **1.92x** | 377 (323) **3.42x** | 446 (395) **4.20x** |  |
| 10495/bench.ts:literal_absent3#user | 109 (99.8) | 183 (180) **1.87x** | 362 (320) **3.39x** | 432 (391) **4.12x** |  |
| 10495/bench.ts:literal_absent3#rss | 81,808 (81,568) | 7,792 (7,760) **0.10x** | 8,568 (8,496) **0.10x** | 9,120 (9,120) **0.11x** |  |
| 10495/bench.ts:literal_absent3#growth | 1.99, 3.99 | 2.00, 4.15 | 1.99, 3.99 | 2.01, 4.02 |  |
| 10495/bench.ts:proto_data3 | 11 (10.7) | 595 (573) **55.20x** | 599 (588) **57.61x** | 592 (576) **53.46x** |  |
| 10495/bench.ts:proto_data3#wall | 88.9 (82.1) | 758 (694) **8.68x** | 769 (713) **9.07x** | 738 (703) **8.34x** |  |
| 10495/bench.ts:proto_data3#user | 85.5 (81.1) | 724 (689) **8.61x** | 719 (707) **8.93x** | 718 (697) **8.36x** |  |
| 10495/bench.ts:proto_data3#rss | 81,952 (81,664) | 7,824 (7,744) **0.10x** | 8,496 (8,480) **0.10x** | 9,120 (9,120) **0.11x** |  |
| 10495/bench.ts:proto_data3#growth | 2.00, 4.00 | 2.00, 4.02 | 2.01, 4.32 | 1.99, 4.00 |  |
| 10495/bench.ts:lru_plain | 13.5 (13.4) | 86.4 (85.8) **6.52x** | 164 (153) **12.06x** | 144 (137) **10.60x** |  |
| 10495/bench.ts:lru_plain#wall | 88.2 (80.2) | 115 (109) **1.43x** | 220 (188) **2.53x** | 187 (172) **2.22x** |  |
| 10495/bench.ts:lru_plain#user | 89.1 (84.7) | 107 (105) **1.30x** | 194 (185) **2.32x** | 179 (169) **2.12x** |  |
| 10495/bench.ts:lru_plain#rss | 82,176 (81,984) | 7,760 (7,680) **0.09x** | 8,488 (8,448) **0.10x** | 9,120 (9,120) **0.11x** |  |
| 10495/bench.ts:lru_plain#growth | 1.98, 4.10 | 2.01, 4.02 | 1.99, 3.98 | 2.00, 4.01 |  |
| 10495/bench.ts:lru_get_opts | 13.5 (13.4) | 108 (106) **8.37x** | 406 (393) **30.58x** | 437 (429) **33.24x** |  |
| 10495/bench.ts:lru_get_opts#wall | 89.6 (81.4) | 176 (136) **1.87x** | 514 (478) **6.10x** | 556 (526) **6.48x** |  |
| 10495/bench.ts:lru_get_opts#user | 92.7 (86.7) | 134 (129) **1.54x** | 491 (474) **5.58x** | 530 (520) **6.06x** |  |
| 10495/bench.ts:lru_get_opts#rss | 84,120 (83,936) | 22,832 (15,568) **0.27x** | 14,232 (14,208) **0.18x** | 15,072 (15,040) **0.18x** |  |
| 10495/bench.ts:lru_get_opts#growth | 2.00, 3.99 | 1.98, 3.98 | 2.00, 4.00 | 1.99, 4.00 |  |
| 10495/bench.ts:str_length | 11.2 (10.6) | 14.5 (13.6) **1.24x** | 47.4 (44.1) **4.16x** | 43.8 (42.3) **4.01x** |  |
| 10495/bench.ts:str_length#wall | 84.6 (76.3) | 25.9 (20.4) **0.32x** | 66.2 (59.8) **0.76x** | 74.4 (58.4) **0.87x** |  |
| 10495/bench.ts:str_length#user | 83.2 (78.4) | 20.1 (18.2) **0.24x** | 59.5 (55.8) **0.70x** | 58.8 (55.8) **0.73x** |  |
| 10495/bench.ts:str_length#rss | 81,960 (81,600) | 7,776 (7,744) **0.09x** | 8,488 (8,464) **0.10x** | 9,120 (9,120) **0.11x** |  |
| 10495/bench.ts:str_length#growth | 1.99, 3.98 | 2.01, 4.00 | 1.96, 3.92 | 2.00, 4.01 |  |
| 10495/bench.ts:str_ctor_name | 175 (152) | 399 (390) **2.35x** | 435 (415) **2.64x** | 4,715 (4,378) **29.09x** |  |
| 10495/bench.ts:str_ctor_name#wall | 282 (245) | 490 (475) **1.80x** | 551 (510) **2.04x** | 5,694 (5,336) **21.35x** |  |
| 10495/bench.ts:str_ctor_name#user | 275 (248) | 483 (470) **1.80x** | 524 (499) **2.02x** | 5,631 (5,325) **21.86x** |  |
| 10495/bench.ts:str_ctor_name#rss | 81,848 (81,552) | 8,000 (7,968) **0.10x** | 8,544 (8,512) **0.10x** | 9,136 (9,136) **0.11x** |  |
| 10495/bench.ts:str_ctor_name#growth | 2.02, 4.01 | 2.01, 4.02 | 2.00, 4.02 | 1.98, 3.98 |  |
| 10495/miss.js:hit_plain | 10.1 (10.1) | 10.4 (9.44) **1.02x** | 10.9 (10.6) **1.16x** | 17.2 (17.1) **1.76x** |  |
| 10495/miss.js:hit_plain#wall | 53.5 (46.8) | 27.6 (17) **0.74x** | 22.7 (17.3) **0.67x** | 35.6 (27.1) **0.68x** |  |
| 10495/miss.js:hit_plain#user | 43 (40.8) | 16 (13.3) **0.36x** | 15 (14.3) **0.36x** | 26 (24.4) **0.61x** |  |
| 10495/miss.js:hit_plain#rss | 56,000 (55,888) | 7,344 (7,296) **0.13x** | 8,352 (8,320) **0.15x** | 7,128 (7,056) **0.13x** |  |
| 10495/miss.js:hit_plain#growth | 1.99, 3.97 | 2.02, 4.00 | 1.97, 3.93 | 2.17, 3.80 |  |
| 10495/miss.js:miss_plain | 6.09 (6.01) | 103 (98.4) **16.41x** | 103 (97.6) **17.05x** | 159 (148) **26.31x** |  |
| 10495/miss.js:miss_plain#wall | 46.4 (41.6) | 174 (133) **3.52x** | 158 (124) **3.40x** | 219 (185) **4.84x** |  |
| 10495/miss.js:miss_plain#user | 38.9 (35.6) | 128 (120) **3.34x** | 123 (120) **3.39x** | 200 (182) **5.39x** |  |
| 10495/miss.js:miss_plain#rss | 56,152 (55,968) | 7,392 (7,360) **0.13x** | 8,408 (8,368) **0.15x** | 7,136 (7,056) **0.13x** |  |
| 10495/miss.js:miss_plain#growth | 1.98, 3.92 | 2.18, 4.55 | 2.08, 3.81 | 1.90, 3.79 |  |
| 10495/miss.js:miss_class | 6.1 (6.02) | 138 (130) **22.39x** | 133 (130) **22.22x** | 209 (198) **35.06x** |  |
| 10495/miss.js:miss_class#wall | 44.5 (41.1) | 216 (172) **4.75x** | 173 (165) **4.15x** | 293 (265) **6.71x** |  |
| 10495/miss.js:miss_class#user | 38.6 (36.3) | 168 (158) **4.51x** | 162 (158) **4.47x** | 258 (246) **7.18x** |  |
| 10495/miss.js:miss_class#rss | 56,104 (56,000) | 7,872 (7,792) **0.14x** | 8,448 (8,432) **0.15x** | 9,080 (9,056) **0.16x** |  |
| 10495/miss.js:miss_class#growth | 1.98, 3.99 | 2.00, 4.02 | 2.00, 3.99 | 1.98, 4.03 |  |
| 10495/miss.js:miss_create | 6.1 (5.83) | 96.7 (93.1) **16.71x** | 96.1 (93.9) **16.31x** | 213 (202) **35.78x** |  |
| 10495/miss.js:miss_create#wall | 44.6 (39.8) | 152 (117) **3.46x** | 166 (120) **3.33x** | 295 (251) **6.32x** |  |
| 10495/miss.js:miss_create#user | 37.8 (33.8) | 119 (115) **3.18x** | 117 (115) **3.10x** | 259 (246) **6.78x** |  |
| 10495/miss.js:miss_create#rss | 56,168 (56,048) | 7,376 (7,344) **0.13x** | 8,400 (8,352) **0.15x** | 7,072 (7,056) **0.13x** |  |
| 10495/miss.js:miss_create#growth | 1.99, 3.96 | 2.00, 4.02 | 2.11, 4.09 | 2.00, 4.07 |  |
| 10509/args.cjs:read_arguments | 12.1 (11.7) | 145 (133) **12.01x** | 140 (137) **11.98x** | 365 (352) **30.62x** |  |
| 10509/args.cjs:read_arguments#wall | 59.3 (52) | 221 (166) **3.50x** | 186 (170) **3.38x** | 466 (429) **7.97x** |  |
| 10509/args.cjs:read_arguments#user | 56 (49) | 177 (162) **3.25x** | 171 (166) **3.25x** | 441 (425) **8.25x** |  |
| 10509/args.cjs:read_arguments#rss | 58,312 (58,064) | 25,656 (13,200) **0.44x** | 18,144 (18,128) **0.35x** | 15,040 (15,008) **0.26x** |  |
| 10509/args.cjs:read_arguments#growth | 1.98, 3.91 | 2.00, 4.02 | 2.02, 3.98 | 1.99, 3.99 |  |
| 10509/args.cjs:read_named | 6 (5.87) | 13.9 (13.3) **2.30x** | 26.5 (24.6) **4.32x** | 38 (37.5) **6.54x** |  |
| 10509/args.cjs:read_named#wall | 49.4 (43.9) | 64 (22.5) **1.31x** | 44 (38.5) **1.06x** | 63.8 (54.5) **1.55x** |  |
| 10509/args.cjs:read_named#user | 44 (41.9) | 20.5 (18.8) **0.48x** | 34.7 (31.4) **0.79x** | 51.5 (50) **1.23x** |  |
| 10509/args.cjs:read_named#rss | 58,136 (57,984) | 17,360 (17,296) **0.30x** | 18,168 (18,128) **0.31x** | 15,040 (14,976) **0.26x** |  |
| 10509/args.cjs:read_named#growth | 1.99, 3.99 | 1.91, 3.78 | 1.90, 3.67 | 2.00, 3.98 |  |
| 10509/args.cjs:escape_arguments | 13.9 (11.7) | 92.8 (89.3) **6.51x** | 218 (213) **15.77x** | 630 (567) **43.25x** |  |
| 10509/args.cjs:escape_arguments#wall | 58.1 (51.9) | 138 (118) **2.55x** | 322 (269) **5.54x** | 770 (692) **12.95x** |  |
| 10509/args.cjs:escape_arguments#user | 56 (48.7) | 114 (109) **2.04x** | 268 (258) **4.91x** | 745 (686) **13.10x** |  |
| 10509/args.cjs:escape_arguments#rss | 66,096 (65,152) | 22,032 (13,776) **0.34x** | 26,480 (26,464) **0.40x** | 27,616 (27,584) **0.42x** |  |
| 10509/args.cjs:escape_arguments#growth | 1.61, 2.90 | 1.97, 4.00 | 2.00, 3.98 | 1.97, 3.96 |  |
| 10509/args.cjs:escape_rest | 16.2 (13.7) | 88.3 (80) **5.45x** | 206 (194) **13.20x** | 292 (278) **19.59x** |  |
| 10509/args.cjs:escape_rest#wall | 70.4 (58) | 143 (112) **2.08x** | 296 (244) **4.48x** | 398 (346) **6.30x** |  |
| 10509/args.cjs:escape_rest#user | 66.2 (58.1) | 108 (98.8) **1.69x** | 250 (236) **3.99x** | 356 (340) **6.01x** |  |
| 10509/args.cjs:escape_rest#rss | 65,832 (65,328) | 14,552 (14,464) **0.22x** | 26,352 (26,320) **0.40x** | 27,512 (27,472) **0.42x** |  |
| 10509/args.cjs:escape_rest#growth | 1.33, 2.43 | 2.01, 3.91 | 2.00, 4.02 | 1.99, 3.99 |  |
| 10509/args-sloppy.cjs:read_arguments | 3.42 (2.44) | 28.7 (27) **9.03x** | 30 (27.7) **9.98x** | 73.8 (70.2) **22.81x** |  |
| 10509/args-sloppy.cjs:read_arguments#wall | 47.2 (42) | 87.9 (43.7) **1.85x** | 81.1 (42) **1.85x** | 142 (101) **2.83x** |  |
| 10509/args-sloppy.cjs:read_arguments#user | 43.9 (40.1) | 37.4 (35) **0.86x** | 37.9 (36.5) **0.92x** | 93.2 (88) **2.10x** |  |
| 10509/args-sloppy.cjs:read_arguments#rss | 58,360 (58,224) | 17,312 (13,120) **0.30x** | 18,056 (13,920) **0.31x** | 14,920 (14,912) **0.26x** |  |
| 10509/args-sloppy.cjs:read_arguments#growth | 0.86, 1.71 | 1.98, 4.14 | 1.97, 3.92 | 2.01, 3.94 |  |
| 10509/args-sloppy.cjs:escape_arguments | 25.8 (16.1) | 148 (144) **6.24x** | 299 (262) **11.68x** | 644 (610) **26.21x** |  |
| 10509/args-sloppy.cjs:escape_arguments#wall | 81 (54.6) | 235 (184) **2.98x** | 418 (373) **5.22x** | 824 (769) **10.58x** |  |
| 10509/args-sloppy.cjs:escape_arguments#user | 79.4 (54.2) | 180 (176) **2.42x** | 359 (319) **4.56x** | 786 (737) **10.35x** |  |
| 10509/args-sloppy.cjs:escape_arguments#rss | 73,488 (73,328) | 16,960 (13,920) **0.23x** | 25,464 (25,456) **0.35x** | 25,696 (25,664) **0.35x** |  |
| 10509/args-sloppy.cjs:escape_arguments#growth | 1.68, 2.69 | 1.97, 3.97 | 1.99, 4.27 | 1.98, 3.97 |  |
| 10871/fixture.js:plain | 49.8 (46.9) | 42.4 (40.8) **0.87x** | 191 (178) **3.80x** | 177 (175) **3.61x** |  |
| 10871/fixture.js:plain#wall | 100 (91.5) | 99.4 (57.2) **0.94x** | 266 (224) **2.59x** | 254 (216) **2.60x** |  |
| 10871/fixture.js:plain#user | 93.3 (88.2) | 52.5 (51.1) **0.58x** | 216 (212) **2.30x** | 216 (213) **2.34x** |  |
| 10871/fixture.js:plain#rss | 57,952 (57,216) | 5,096 (5,072) **0.09x** | 7,920 (7,920) **0.14x** | 5,488 (5,488) **0.09x** |  |
| 10871/fixture.js:plain#growth | 2.00, 3.99 | 2.02, 4.26 | 1.99, 3.99 | 2.00, 4.00 |  |
| 10871/fixture.js:desc | 47.3 (46) | 43 (39.7) **0.88x** | 748 (724) **15.90x** | 657 (651) **14.71x** |  |
| 10871/fixture.js:desc#wall | 96.8 (92) | 97.1 (60.7) **0.99x** | 927 (873) **9.74x** | 821 (798) **9.09x** |  |
| 10871/fixture.js:desc#user | 89.9 (86.8) | 53.8 (50) **0.59x** | 892 (858) **10.04x** | 790 (785) **9.34x** |  |
| 10871/fixture.js:desc#rss | 58,104 (57,264) | 5,880 (5,872) **0.10x** | 8,008 (8,000) **0.14x** | 5,968 (5,968) **0.10x** |  |
| 10871/fixture.js:desc#growth | 1.99, 3.97 | 2.18, 4.31 | 2.00, 4.01 | 2.00, 4.02 |  |
| 10871/untyped.ts:plain | 11.9 (11.7) | 10.3 (10.2) **0.88x** | 54.7 (45.2) **4.57x** | 44.2 (41.7) **3.70x** |  |
| 10871/untyped.ts:plain#wall | 84.7 (77.4) | 65.1 (53.6) **0.73x** | 109 (58.2) **1.27x** | 95 (69.1) **1.11x** |  |
| 10871/untyped.ts:plain#user | 82.7 (78.3) | 14.9 (14.2) **0.19x** | 56.5 (54.6) **0.72x** | 58.3 (54) **0.73x** |  |
| 10871/untyped.ts:plain#rss | 83,008 (82,416) | 6,064 (6,048) **0.07x** | 9,296 (9,248) **0.11x** | 6,176 (6,176) **0.07x** |  |
| 10871/untyped.ts:plain#growth | 1.99, 4.01 | 2.04, 4.01 | 1.69, 3.31 | 2.01, 4.00 |  |
| 10871/untyped.ts:desc | 11.8 (11.3) | 170 (158) **14.27x** | 198 (191) **16.89x** | 144 (138) **12.05x** |  |
| 10871/untyped.ts:desc#wall | 88.4 (78.1) | 245 (197) **2.90x** | 296 (243) **3.37x** | 223 (180) **2.52x** |  |
| 10871/untyped.ts:desc#user | 84.2 (76.1) | 204 (192) **2.44x** | 234 (225) **2.79x** | 176 (170) **2.10x** |  |
| 10871/untyped.ts:desc#rss | 83,072 (82,592) | 6,448 (6,384) **0.08x** | 9,424 (9,312) **0.11x** | 6,448 (6,448) **0.08x** |  |
| 10871/untyped.ts:desc#growth | 1.94, 3.86 | 1.83, 3.67 | 1.97, 3.94 | 2.00, 4.01 |  |
| 10166/regex-test-literal.ts:100 | 0.00357 (0.00343) | 0.00754 (0.00743) **2.19x** | 0.00786 (0.00741) **2.26x** | 0.0101 (0.01) **2.94x** |  |
| 10166/regex-test-literal.ts:100#wall | 411 (408) | 351 (347) **0.86x** | 371 (351) **0.87x** | 355 (348) **0.86x** |  |
| 10166/regex-test-literal.ts:100#user | 444 (417) | 341 (316) **0.77x** | 329 (323) **0.77x** | 343 (331) **0.78x** |  |
| 10166/regex-test-literal.ts:100#rss | 86,040 (85,728) | 12,832 (12,768) **0.16x** | 13,880 (13,856) **0.16x** | 14,800 (14,768) **0.17x** |  |
| 10166/regex-test-literal.ts:1000 | 0.0445 (0.0414) | 0.0768 (0.0749) **1.75x** | 0.0771 (0.0752) **1.74x** | 0.107 (0.0994) **2.39x** |  |
| 10166/regex-test-literal.ts:1000#wall | 416 (402) | 368 (346) **0.86x** | 349 (346) **0.84x** | 352 (347) **0.85x** |  |
| 10166/regex-test-literal.ts:1000#user | 422 (414) | 333 (311) **0.80x** | 342 (325) **0.81x** | 342 (322) **0.82x** |  |
| 10166/regex-test-literal.ts:1000#rss | 85,008 (84,480) | 13,856 (12,944) **0.16x** | 14,016 (13,984) **0.17x** | 14,944 (14,912) **0.18x** |  |
| 10166/regex-test-literal.ts:10000 | 0.454 (0.436) | 0.813 (0.735) **1.82x** | 0.795 (0.759) **1.73x** | 1.13 (1.09) **2.61x** |  |
| 10166/regex-test-literal.ts:10000#wall | 413 (404) | 353 (349) **0.89x** | 359 (350) **0.90x** | 356 (349) **0.86x** |  |
| 10166/regex-test-literal.ts:10000#user | 414 (405) | 344 (323) **0.81x** | 344 (298) **0.82x** | 345 (323) **0.84x** |  |
| 10166/regex-test-literal.ts:10000#rss | 87,136 (86,704) | 16,544 (16,528) **0.20x** | 17,616 (17,552) **0.21x** | 15,480 (15,472) **0.18x** |  |
| 10166/regex-test-literal.ts:100000 | 4.54 (4.37) | 7.76 (7.61) **1.74x** | 7.75 (7.42) **1.78x** | 10.1 (9.91) **2.35x** |  |
| 10166/regex-test-literal.ts:100000#wall | 439 (428) | 391 (381) **0.94x** | 394 (376) **0.92x** | 420 (390) **0.98x** |  |
| 10166/regex-test-literal.ts:100000#user | 448 (428) | 374 (363) **0.85x** | 378 (359) **0.84x** | 388 (352) **0.86x** |  |
| 10166/regex-test-literal.ts:100000#rss | 105,088 (104,688) | 53,760 (53,728) **0.51x** | 54,848 (54,816) **0.52x** | 61,904 (61,440) **0.59x** |  |
| 10166/regex-test-literal.ts:1000000 | 45.1 (44.1) | 78.7 (76.6) **1.70x** | 81.9 (77.5) **1.79x** | 104 (101) **2.29x** |  |
| 10166/regex-test-literal.ts:1000000#wall | 778 (725) | 1,199 (1,106) **1.50x** | 1,241 (1,117) **1.58x** | 1,537 (1,431) **1.92x** |  |
| 10166/regex-test-literal.ts:1000000#user | 892 (810) | 1,115 (1,078) **1.28x** | 1,167 (1,097) **1.33x** | 1,467 (1,407) **1.66x** |  |
| 10166/regex-test-literal.ts:1000000#rss | 230,568 (226,864) | 159,488 (159,392) **0.69x** | 160,704 (160,656) **0.70x** | 156,448 (155,904) **0.68x** |  |
| 10166/regex-test-literal-unicode.ts:100 | 0.00374 (0.00352) | 0.00864 (0.00816) **2.45x** | 0.00853 (0.00839) **2.40x** | 0.0114 (0.0105) **3.00x** |  |
| 10166/regex-test-literal-unicode.ts:100#wall | 423 (406) | 356 (346) **0.85x** | 384 (348) **0.87x** | 355 (348) **0.86x** |  |
| 10166/regex-test-literal-unicode.ts:100#user | 443 (411) | 342 (310) **0.76x** | 329 (304) **0.76x** | 335 (331) **0.76x** |  |
| 10166/regex-test-literal-unicode.ts:100#rss | 86,088 (85,488) | 12,840 (12,784) **0.15x** | 13,888 (13,856) **0.16x** | 14,800 (14,768) **0.17x** |  |
| 10166/regex-test-literal-unicode.ts:1000 | 0.0436 (0.0432) | 0.0888 (0.0854) **1.99x** | 0.0885 (0.0856) **2.01x** | 0.106 (0.104) **2.30x** |  |
| 10166/regex-test-literal-unicode.ts:1000#wall | 410 (402) | 356 (346) **0.88x** | 355 (347) **0.85x** | 351 (348) **0.85x** |  |
| 10166/regex-test-literal-unicode.ts:1000#user | 416 (380) | 340 (309) **0.80x** | 342 (323) **0.82x** | 343 (330) **0.83x** |  |
| 10166/regex-test-literal-unicode.ts:1000#rss | 84,936 (84,608) | 13,008 (12,944) **0.15x** | 14,000 (13,984) **0.16x** | 14,944 (14,928) **0.18x** |  |
| 10166/regex-test-literal-unicode.ts:10000 | 0.474 (0.456) | 0.91 (0.873) **1.95x** | 0.888 (0.854) **1.87x** | 1.1 (1.05) **2.28x** |  |
| 10166/regex-test-literal-unicode.ts:10000#wall | 421 (407) | 360 (352) **0.87x** | 355 (348) **0.86x** | 359 (352) **0.85x** |  |
| 10166/regex-test-literal-unicode.ts:10000#user | 417 (344) | 342 (320) **0.81x** | 343 (324) **0.82x** | 344 (335) **0.83x** |  |
| 10166/regex-test-literal-unicode.ts:10000#rss | 87,400 (87,312) | 16,784 (16,688) **0.19x** | 17,728 (17,712) **0.21x** | 15,688 (15,664) **0.18x** |  |
| 10166/regex-test-literal-unicode.ts:100000 | 4.61 (4.46) | 10.4 (8.76) **2.09x** | 8.97 (8.8) **1.94x** | 10.7 (10.5) **2.32x** |  |
| 10166/regex-test-literal-unicode.ts:100000#wall | 441 (433) | 415 (390) **0.94x** | 419 (407) **0.93x** | 416 (371) **0.93x** |  |
| 10166/regex-test-literal-unicode.ts:100000#user | 447 (443) | 386 (311) **0.86x** | 395 (359) **0.86x** | 368 (361) **0.85x** |  |
| 10166/regex-test-literal-unicode.ts:100000#rss | 105,832 (105,568) | 62,152 (61,520) **0.59x** | 63,224 (62,576) **0.60x** | 67,664 (67,488) **0.64x** |  |
| 10166/regex-test-literal-unicode.ts:1000000 | 46.2 (44.6) | 90.8 (87) **1.96x** | 88.6 (87.6) **2.06x** | 107 (104) **2.35x** |  |
| 10166/regex-test-literal-unicode.ts:1000000#wall | 746 (700) | 1,295 (1,218) **1.74x** | 1,303 (1,214) **1.89x** | 1,562 (1,473) **2.16x** |  |
| 10166/regex-test-literal-unicode.ts:1000000#user | 776 (722) | 1,229 (1,189) **1.62x** | 1,216 (1,186) **1.71x** | 1,487 (1,442) **1.99x** |  |
| 10166/regex-test-literal-unicode.ts:1000000#rss | 212,856 (208,368) | 166,960 (166,224) **0.78x** | 168,000 (167,312) **0.79x** | 177,088 (176,912) **0.83x** |  |
| 10166/standalone.ts#split ascii n=1000 ok | 0.2 (0.2) | 18.4 (1.6) **86.60x** | 23 (19.4) **101.00x** | 16.9 (2.4) **80.25x** |  |
| 10166/standalone.ts#split unicode n=1000 ok | 0.8 (0.5) | 1.65 (1.5) **2.24x** | 1.6 (1.5) **2.03x** | 1.5 (1.4) **1.94x** |  |
| 10166/standalone.ts#replace cb unicode n=1000 ok | 0.4 (0.3) | 1.15 (0.9) **2.89x** | 1 (0.9) **2.40x** | 1 (0.9) **2.35x** |  |
| 10166/standalone.ts#exec global ascii n=1000 ok | 0.6 (0.5) | 0.7 (0.6) **1.20x** | 0.7 (0.7) **1.16x** | 0.9 (0.9) **1.52x** |  |
| 10166/standalone.ts#split ascii n=2000 ok | 0.2 (0.2) | 0.5 (0.5) **2.50x** | 0.5 (0.5) **2.50x** | 0.6 (0.6) **3.25x** |  |
| 10166/standalone.ts#split unicode n=2000 ok | 0.4 (0.3) | 2.9 (2.7) **6.92x** | 2.8 (2.7) **6.65x** | 2.9 (2.8) **6.67x** |  |
| 10166/standalone.ts#replace cb unicode n=2000 ok | 0.4 (0.3) | 1.8 (1.7) **4.94x** | 1.85 (1.7) **4.94x** | 1.9 (1.8) **4.88x** |  |
| 10166/standalone.ts#exec global ascii n=2000 ok | 0.5 (0.3) | 1.2 (1.2) **2.37x** | 1.3 (1.2) **2.51x** | 1.75 (1.7) **3.33x** |  |
| 10166/standalone.ts#split ascii n=4000 ok | 0.5 (0.5) | 1 (0.9) **1.58x** | 1 (0.9) **1.58x** | 1.2 (1.1) **1.86x** |  |
| 10166/standalone.ts#split unicode n=4000 ok | 0.5 (0.5) | 5.8 (5.6) **9.99x** | 5.65 (5.4) **9.46x** | 5.85 (5.6) **9.82x** |  |
| 10166/standalone.ts#replace cb unicode n=4000 ok | 0.95 (0.8) | 3.65 (3.4) **3.81x** | 3.6 (3.5) **3.67x** | 3.7 (3.5) **3.74x** |  |
| 10166/standalone.ts#exec global ascii n=4000 ok | 0.6 (0.6) | 6.3 (3.6) **10.96x** | 6.4 (5.5) **9.87x** | 5.1 (4.3) **8.14x** |  |
| 10166/standalone.ts#split ascii n=10000 ok | 1 (0.9) | 2.3 (2.2) **2.04x** | 2.4 (2.3) **2.06x** | 3 (2.9) **2.52x** |  |
| 10166/standalone.ts#split unicode n=10000 ok | 1 (0.9) | 17.3 (16.9) **16.44x** | 13.8 (13.2) **13.48x** | 22 (21.4) **20.37x** |  |
| 10166/standalone.ts#replace cb unicode n=10000 ok | 2.05 (1.7) | 12.1 (11.8) **6.35x** | 12.3 (12) **6.59x** | 16.2 (15.9) **8.44x** |  |
| 10166/standalone.ts#exec global ascii n=10000 ok | 2 (1.5) | 6.75 (6.4) **3.53x** | 6.35 (6.1) **3.42x** | 9.7 (9.5) **5.01x** |  |
| 10166/standalone.ts#test literal-in-loop 1M ok | 74.8 (49.9) | 78.2 (72.7) **1.24x** | 76 (73.4) **1.22x** | 130 (124) **2.00x** |  |
| 10166/standalone.ts#test hoisted regex 1M ok | 19.8 (18.1) | 59 (56.3) **3.13x** | 57 (55.9) **3.18x** | 91.9 (86.5) **4.73x** |  |
| 10166/standalone.ts#wall | 270 (223) | 336 (287) **1.33x** | 338 (313) **1.31x** | 411 (384) **1.60x** |  |
| 10166/standalone.ts#user | 361 (301) | 266 (255) **0.80x** | 262 (251) **0.78x** | 360 (342) **1.03x** |  |
| 10166/standalone.ts#rss | 237,544 (230,080) | 120,960 (120,912) **0.50x** | 120,976 (120,864) **0.50x** | 119,704 (119,376) **0.49x** |  |
| 10166/semantics.js | 28.1 (25.8) | 3.79 (2.62) **0.12x** | 4.18 (2.98) **0.14x** | 7.77 (6.87) **0.29x** |  |
| 10166/semantics.js#wall | 41.8 (32.7) | 64.8 (50.6) **1.49x** | 60.7 (17.6) **1.46x** | 51.9 (18.2) **1.31x** |  |
| 10166/semantics.js#user | 28.1 (25.8) | 3.79 (2.62) **0.12x** | 4.18 (2.98) **0.14x** | 7.77 (6.87) **0.29x** |  |
| 10166/semantics.js#rss | 51,632 (51,408) | 8,968 (8,960) **0.17x** | 9,608 (9,600) **0.19x** | 10,360 (10,336) **0.20x** |  |
| 10166/semantics-patched.js | 29.9 (24.7) |  |  | 7.92 (6.55) **0.25x** |  |
| 10166/semantics-patched.js#wall | 41.4 (31) |  |  | 55.3 (44) **1.25x** |  |
| 10166/semantics-patched.js#user | 29.9 (24.7) |  |  | 7.92 (6.55) **0.25x** |  |
| 10166/semantics-patched.js#rss | 51,440 (51,136) |  |  | 8,984 (8,976) **0.17x** |  |
| 13139/bigreg.ts | 117 (105) | 358 (335) **3.21x** | 346 (336) **3.26x** | 389 (385) **3.69x** |  |
| 13139/bigreg.ts#wall | 124 (100) | 415 (388) **3.55x** | 401 (385) **3.64x** | 433 (422) **3.93x** |  |
| 13139/bigreg.ts#user | 117 (105) | 358 (335) **3.21x** | 346 (336) **3.26x** | 389 (385) **3.69x** |  |
| 13139/bigreg.ts#rss | 83,152 (82,784) | 12,232 (12,224) **0.15x** | 13,168 (13,168) **0.16x** | 13,992 (13,984) **0.17x** |  |
| 13139/groups.ts:g0 | 15.9 (15.4) | 93.2 (83.1) **5.78x** | 89.4 (87.6) **5.52x** | 108 (97.8) **6.41x** |  |
| 13139/groups.ts:g0#wall | 105 (80.8) | 136 (105) **1.40x** | 155 (113) **1.45x** | 158 (134) **1.61x** |  |
| 13139/groups.ts:g0#user | 101 (85.2) | 116 (102) **1.24x** | 110 (107) **1.17x** | 141 (124) **1.42x** |  |
| 13139/groups.ts:g0#rss | 83,664 (83,472) | 12,616 (12,560) **0.15x** | 13,400 (13,392) **0.16x** | 14,192 (14,160) **0.17x** |  |
| 13139/groups.ts:g0#growth | 1.93, 3.85 | 1.99, 3.97 | 1.95, 3.88 | 1.97, 3.93 |  |
| 13139/groups.ts:g1 | 18.4 (17.9) | 251 (244) **13.58x** | 293 (246) **14.47x** | 276 (260) **14.44x** |  |
| 13139/groups.ts:g1#wall | 94.1 (83.9) | 323 (299) **3.67x** | 355 (312) **3.73x** | 355 (324) **3.82x** |  |
| 13139/groups.ts:g1#user | 90.6 (81.9) | 306 (296) **3.48x** | 347 (295) **3.63x** | 336 (320) **3.75x** |  |
| 13139/groups.ts:g1#rss | 83,816 (83,392) | 12,640 (12,608) **0.15x** | 13,440 (13,408) **0.16x** | 14,224 (14,208) **0.17x** |  |
| 13139/groups.ts:g1#growth | 1.98, 3.89 | 2.01, 4.01 | 2.01, 4.80 | 1.98, 3.97 |  |
| 13139/groups.ts:g18 | 41.9 (40.9) | 337 (331) **8.56x** | 356 (333) **8.78x** | 401 (377) **9.92x** |  |
| 13139/groups.ts:g18#wall | 119 (112) | 438 (405) **3.90x** | 469 (411) **4.05x** | 521 (463) **4.59x** |  |
| 13139/groups.ts:g18#user | 121 (112) | 408 (401) **3.65x** | 427 (403) **3.75x** | 491 (459) **4.35x** |  |
| 13139/groups.ts:g18#rss | 83,792 (83,504) | 12,656 (12,624) **0.15x** | 13,376 (13,376) **0.16x** | 14,248 (14,224) **0.17x** |  |
| 13139/groups.ts:g18#growth | 2.03, 3.98 | 2.01, 3.97 | 2.03, 3.99 | 2.00, 4.05 |  |
| 13139/groups.ts:test18 | 18.7 (18.5) | 31.6 (28.4) **1.67x** | 31 (29.1) **1.67x** | 34.7 (34.3) **1.90x** |  |
| 13139/groups.ts:test18#wall | 94.6 (82.7) | 85.6 (43.2) **0.93x** | 69.1 (41) **0.65x** | 54.9 (49.9) **0.64x** |  |
| 13139/groups.ts:test18#user | 95.4 (88.8) | 41 (36.5) **0.45x** | 40.4 (37.1) **0.44x** | 48 (46.7) **0.55x** |  |
| 13139/groups.ts:test18#rss | 81,872 (81,552) | 7,584 (7,552) **0.09x** | 8,528 (8,480) **0.10x** | 9,232 (9,232) **0.11x** |  |
| 13139/groups.ts:test18#growth | 1.95, 3.96 | 2.18, 4.06 | 2.06, 3.99 | 1.97, 4.08 |  |
| 13139/groups.ts:control | 0.685 (0.28) | 1.98 (1.95) **3.15x** | 2.79 (2.34) **5.10x** | 2 (1.97) **3.05x** |  |
| 13139/groups.ts:control#wall | 74.7 (59.8) | 13.3 (7.35) **0.19x** | 13 (8.79) **0.29x** | 36.2 (10.4) **0.51x** |  |
| 13139/groups.ts:control#user | 66.9 (56.6) | 5.45 (4.5) **0.08x** | 5.89 (4.98) **0.09x** | 8.9 (7.65) **0.13x** |  |
| 13139/groups.ts:control#rss | 81,720 (81,120) | 7,424 (7,392) **0.09x** | 8,352 (8,336) **0.10x** | 9,120 (9,104) **0.11x** |  |
| 13139/groups.ts:control#growth | 0.82, 1.68 | 1.72, 3.50 | 1.67, 3.09 | 2.04, 4.02 |  |
| 17617/bench.ts:uuid_v4 | 125 (123) | 206 (199) **1.72x** | 204 (200) **1.59x** |  | 484 (467) **3.81x** |
| 17617/bench.ts:uuid_v4#wall | 235 (224) | 300 (251) **1.26x** | 275 (246) **1.19x** |  | 628 (584) **2.66x** |
| 17617/bench.ts:uuid_v4#user | 258 (249) | 258 (243) **1.06x** | 250 (242) **0.96x** |  | 586 (563) **2.31x** |
| 17617/bench.ts:uuid_v4#rss | 89,248 (88,128) | 15,528 (15,440) **0.17x** | 15,992 (15,968) **0.18x** |  | 15,472 (15,408) **0.17x** |
| 17617/bench.ts:uuid_v4#growth | 1.98, 3.99 | 1.94, 3.87 | 1.99, 4.31 |  | 2.00, 4.01 |
| 17617/bench.ts:read_only | 30.5 (29.2) | 135 (129) **4.44x** | 135 (130) **4.57x** |  | 414 (403) **13.98x** |
| 17617/bench.ts:read_only#wall | 113 (96.3) | 176 (162) **1.73x** | 213 (166) **1.99x** |  | 552 (490) **5.19x** |
| 17617/bench.ts:read_only#user | 112 (95.8) | 166 (158) **1.52x** | 166 (158) **1.50x** |  | 498 (486) **4.64x** |
| 17617/bench.ts:read_only#rss | 84,336 (83,728) | 9,328 (9,232) **0.11x** | 10,072 (10,032) **0.12x** |  | 9,376 (9,264) **0.11x** |
| 17617/bench.ts:read_only#growth | 1.97, 3.85 | 1.99, 4.01 | 1.99, 3.99 |  | 1.99, 4.00 |
| 17617/bench.ts:hoisted | 71 (69.8) | 176 (169) **2.43x** | 181 (172) **2.61x** |  | 172 (168) **2.41x** |
| 17617/bench.ts:hoisted#wall | 171 (160) | 275 (215) **1.64x** | 271 (218) **1.58x** |  | 278 (209) **1.56x** |
| 17617/bench.ts:hoisted#user | 193 (185) | 214 (207) **1.15x** | 222 (209) **1.25x** |  | 211 (204) **1.18x** |
| 17617/bench.ts:hoisted#rss | 88,976 (88,432) | 17,504 (15,504) **0.19x** | 15,936 (15,936) **0.19x** |  | 15,456 (15,424) **0.17x** |
| 17617/bench.ts:hoisted#growth | 1.97, 3.97 | 1.81, 3.62 | 1.99, 3.97 |  | 2.00, 4.06 |
| 17617/bench.ts:node_crypto | 72.1 (70) | 83 (80.8) **1.18x** | 88.1 (81.4) **1.20x** |  | 86.9 (80.8) **1.19x** |
| 17617/bench.ts:node_crypto#wall | 192 (155) | 158 (110) **0.78x** | 164 (106) **0.87x** |  | 120 (106) **0.66x** |
| 17617/bench.ts:node_crypto#user | 195 (160) | 106 (101) **0.56x** | 112 (102) **0.57x** |  | 110 (102) **0.57x** |
| 17617/bench.ts:node_crypto#rss | 89,144 (88,576) | 17,544 (15,408) **0.20x** | 18,032 (15,968) **0.20x** |  | 17,520 (15,488) **0.20x** |
| 17617/bench.ts:node_crypto#growth | 2.00, 4.01 | 2.00, 3.99 | 1.98, 3.92 |  | 2.02, 4.12 |
| 17663/modules.ts#no parent, same module | 3.4 (3.3) | 4.15 (4.1) **1.18x** | 3.7 (3.6) **1.05x** |  | 4.15 (4) **1.17x** |
| 17663/modules.ts#no parent, other module | 7.15 (6.9) | 11.9 (11.9) **1.63x** | 20.3 (19.6) **2.83x** |  | 19.2 (19) **2.66x** |
| 17663/modules.ts#with parent, same module | 18.4 (17.1) | 19.4 (19.3) **1.03x** | 31.8 (30.6) **1.71x** |  | 19.2 (19.1) **1.05x** |
| 17663/modules.ts#with parent, own modules | 18.4 (17.4) | 21.3 (21.2) **1.15x** | 131 (128) **7.05x** |  | 44.9 (44.6) **2.46x** |
| 17663/modules.ts#wall | 1,513 (1,361) | 1,734 (1,652) **1.16x** | 5,769 (5,273) **3.69x** |  | 2,678 (2,506) **1.78x** |
| 17663/modules.ts#user | 1,504 (1,362) | 1,647 (1,594) **1.10x** | 5,604 (5,203) **3.63x** |  | 2,605 (2,440) **1.74x** |
| 17663/modules.ts#rss | 85,776 (85,344) | 19,648 (16,528) **0.23x** | 20,872 (17,776) **0.30x** |  | 24,104 (16,432) **0.28x** |
| 17663/levels.ts:one1 | 31 (27.9) | 29.4 (27.1) **0.98x** | 68.1 (65.4) **2.27x** |  | 31.2 (26.7) **0.98x** |
| 17663/levels.ts:one1#wall | 119 (104) | 48.7 (37.7) **0.41x** | 91.6 (89.7) **0.82x** |  | 52.3 (43.1) **0.49x** |
| 17663/levels.ts:one1#user | 127 (113) | 39.1 (35) **0.33x** | 84.6 (81.7) **0.72x** |  | 43.3 (36.2) **0.33x** |
| 17663/levels.ts:one1#rss | 86,952 (86,624) | 17,776 (13,584) **0.20x** | 18,576 (14,416) **0.21x** |  | 17,736 (13,456) **0.20x** |
| 17663/levels.ts:one1#growth | 1.94, 3.90 | 1.98, 3.99 | 1.95, 3.92 |  | 1.94, 3.88 |
| 17663/levels.ts:per1 | 30.5 (29.7) | 57.9 (56.7) **1.85x** | 319 (315) **10.26x** |  | 80 (78.6) **2.61x** |
| 17663/levels.ts:per1#wall | 116 (107) | 78.8 (73.8) **0.69x** | 395 (384) **3.54x** |  | 109 (102) **0.97x** |
| 17663/levels.ts:per1#user | 122 (116) | 72 (70.5) **0.60x** | 386 (379) **3.23x** |  | 99.1 (97.7) **0.85x** |
| 17663/levels.ts:per1#rss | 86,856 (86,176) | 16,120 (13,552) **0.19x** | 14,376 (14,368) **0.17x** |  | 17,568 (13,424) **0.18x** |
| 17663/levels.ts:per1#growth | 1.99, 2.75 | 1.99, 4.01 | 1.96, 4.07 |  | 2.00, 3.98 |
| 17663/levels.ts:one4 | 86.2 (84.3) | 115 (114) **1.39x** | 242 (231) **2.65x** |  | 120 (113) **1.31x** |
| 17663/levels.ts:one4#wall | 179 (171) | 149 (144) **0.94x** | 323 (284) **1.75x** |  | 175 (146) **0.91x** |
| 17663/levels.ts:one4#user | 189 (186) | 141 (139) **0.83x** | 292 (280) **1.55x** |  | 147 (139) **0.79x** |
| 17663/levels.ts:one4#rss | 87,224 (86,896) | 15,280 (13,632) **0.19x** | 14,496 (14,464) **0.17x** |  | 17,648 (13,456) **0.20x** |
| 17663/levels.ts:one4#growth | 1.99, 3.31 | 2.00, 4.01 | 1.99, 3.98 |  | 2.00, 4.02 |
| 17663/levels.ts:per4 | 93 (84.9) | 311 (303) **3.25x** | 1,473 (1,365) **14.97x** |  | 349 (339) **3.51x** |
| 17663/levels.ts:per4#wall | 194 (171) | 398 (374) **2.03x** | 1,757 (1,648) **8.83x** |  | 430 (414) **2.12x** |
| 17663/levels.ts:per4#user | 200 (175) | 378 (367) **1.89x** | 1,749 (1,640) **8.46x** |  | 423 (409) **2.03x** |
| 17663/levels.ts:per4#rss | 86,992 (86,640) | 13,536 (13,520) **0.16x** | 14,384 (14,352) **0.17x** |  | 13,432 (13,392) **0.15x** |
| 17663/levels.ts:per4#growth | 2.03, 3.97 | 2.01, 4.27 | 2.00, 4.00 |  | 1.99, 4.01 |
| 17663/levels.ts:one8 | 168 (161) | 288 (268) **1.69x** | 553 (533) **3.43x** |  | 272 (267) **1.64x** |
| 17663/levels.ts:one8#wall | 287 (264) | 383 (327) **1.31x** | 704 (657) **2.57x** |  | 375 (329) **1.28x** |
| 17663/levels.ts:one8#user | 291 (280) | 352 (324) **1.20x** | 667 (640) **2.42x** |  | 331 (323) **1.15x** |
| 17663/levels.ts:one8#rss | 87,360 (87,168) | 13,696 (13,648) **0.16x** | 14,568 (14,560) **0.17x** |  | 13,584 (13,504) **0.16x** |
| 17663/levels.ts:one8#growth | 2.01, 3.99 | 1.97, 4.01 | 1.98, 4.07 |  | 2.05, 4.16 |
| 17663/levels.ts:per8 | 205 (164) | 1,081 (996) **5.39x** | 4,127 (3,910) **21.45x** |  | 1,191 (1,031) **5.95x** |
| 17663/levels.ts:per8#wall | 333 (270) | 1,322 (1,214) **4.04x** | 4,961 (4,697) **15.88x** |  | 1,438 (1,243) **4.45x** |
| 17663/levels.ts:per8#user | 342 (285) | 1,289 (1,198) **3.84x** | 4,862 (4,688) **15.15x** |  | 1,424 (1,238) **4.21x** |
| 17663/levels.ts:per8#rss | 87,272 (87,120) | 13,520 (13,520) **0.15x** | 14,352 (14,352) **0.16x** |  | 13,424 (13,392) **0.15x** |
| 17663/levels.ts:per8#growth | 2.39, 4.06 | 2.00, 3.86 | 1.99, 3.98 |  | 2.02, 4.01 |
| 17663/levels.ts:one16 | 337 (308) | 694 (671) **1.91x** | 1,412 (1,309) **3.93x** |  | 702 (670) **2.01x** |
| 17663/levels.ts:one16#wall | 500 (436) | 861 (821) **1.63x** | 1,714 (1,577) **3.35x** |  | 862 (815) **1.70x** |
| 17663/levels.ts:one16#user | 511 (442) | 837 (812) **1.56x** | 1,695 (1,570) **3.26x** |  | 853 (806) **1.64x** |
| 17663/levels.ts:one16#rss | 88,168 (87,712) | 13,680 (13,664) **0.16x** | 14,456 (14,416) **0.16x** |  | 13,568 (13,536) **0.15x** |
| 17663/levels.ts:one16#growth | 2.03, 5.04 | 1.99, 3.97 | 2.01, 4.01 |  | 2.01, 4.09 |
| 17663/levels.ts:per16 | 424 (318) | 3,801 (3,166) **9.61x** | 10,988 (10,278) **28.69x** |  | 4,034 (3,916) **10.77x** |
| 17663/levels.ts:per16#wall | 619 (454) | 4,560 (3,805) **8.04x** | 13,224 (12,367) **24.06x** |  | 4,910 (4,701) **9.01x** |
| 17663/levels.ts:per16#user | 633 (476) | 4,522 (3,794) **7.76x** | 13,061 (12,332) **23.49x** |  | 4,867 (4,691) **8.81x** |
| 17663/levels.ts:per16#rss | 88,088 (87,840) | 13,552 (13,520) **0.15x** | 14,384 (14,352) **0.16x** |  | 13,424 (13,392) **0.15x** |
| 17663/levels.ts:per16#growth | 1.38, 2.78 | 2.00, 4.04 | 2.06, 4.01 |  | 1.96, 3.89 |
| 18821/none.ts | 169 (135) | 35.8 (33.7) **0.23x** | 47.8 (45.4) **0.31x** |  | 37.5 (35.8) **0.26x** |
| 18821/none.ts#wall | 169 (138) | 116 (108) **0.72x** | 130 (102) **0.83x** |  | 121 (68.4) **0.79x** |
| 18821/none.ts#user | 169 (135) | 35.8 (33.7) **0.23x** | 47.8 (45.4) **0.31x** |  | 37.5 (35.8) **0.26x** |
| 18821/none.ts#rss | 87,208 (86,752) | 10,064 (10,064) **0.12x** | 12,976 (12,976) **0.15x** |  | 10,088 (10,064) **0.12x** |
| 18821/url.ts | 161 (145) | 39.4 (37.3) **0.26x** | 49.6 (47.1) **0.35x** |  | 39.9 (36.6) **0.28x** |
| 18821/url.ts#wall | 152 (135) | 124 (113) **0.84x** | 144 (126) **0.99x** |  | 130 (110) **0.90x** |
| 18821/url.ts#user | 161 (145) | 39.4 (37.3) **0.26x** | 49.6 (47.1) **0.35x** |  | 39.9 (36.6) **0.28x** |
| 18821/url.ts#rss | 87,384 (86,832) | 11,744 (11,744) **0.13x** | 13,368 (13,360) **0.15x** |  | 11,664 (11,664) **0.13x** |
| 18821/params.ts | 171 (148) | 39.4 (37.4) **0.24x** | 49.7 (47.5) **0.33x** |  | 45.1 (42.3) **0.28x** |
| 18821/params.ts#wall | 174 (138) | 130 (115) **0.75x** | 142 (132) **0.91x** |  | 135 (80.1) **0.80x** |
| 18821/params.ts#user | 171 (148) | 39.4 (37.4) **0.24x** | 49.7 (47.5) **0.33x** |  | 45.1 (42.3) **0.28x** |
| 18821/params.ts#rss | 87,440 (86,688) | 11,808 (11,808) **0.14x** | 13,328 (13,328) **0.15x** |  | 11,840 (11,824) **0.14x** |
| 18821/newparams.ts | 157 (149) | 39 (37.2) **0.26x** | 49.3 (47.9) **0.34x** |  | 46.2 (42.9) **0.31x** |
| 18821/newparams.ts#wall | 148 (135) | 126 (113) **0.82x** | 137 (131) **0.92x** |  | 137 (123) **0.89x** |
| 18821/newparams.ts#user | 157 (149) | 39 (37.2) **0.26x** | 49.3 (47.9) **0.34x** |  | 46.2 (42.9) **0.31x** |
| 18821/newparams.ts#rss | 87,112 (86,768) | 11,616 (11,616) **0.13x** | 13,120 (13,120) **0.15x** |  | 11,600 (11,600) **0.13x** |
| 18821/headers.ts | 180 (169) | 39.2 (36.3) **0.22x** | 52 (46.4) **0.28x** |  | 41.2 (40.2) **0.24x** |
| 18821/headers.ts#wall | 165 (152) | 135 (126) **0.78x** | 165 (81.5) **0.90x** |  | 135 (131) **0.78x** |
| 18821/headers.ts#user | 180 (169) | 39.2 (36.3) **0.22x** | 52 (46.4) **0.28x** |  | 41.2 (40.2) **0.24x** |
| 18821/headers.ts#rss | 99,072 (98,544) | 13,528 (13,504) **0.14x** | 15,392 (15,360) **0.15x** |  | 13,536 (13,520) **0.14x** |
| 18821/inst-none.ts | 174 (134) | 47.5 (44.5) **0.26x** | 62.6 (53.7) **0.34x** |  | 47.1 (43.6) **0.26x** |
| 18821/inst-none.ts#wall | 156 (135) | 132 (89.1) **0.75x** | 157 (127) **0.88x** |  | 126 (87.6) **0.74x** |
| 18821/inst-none.ts#user | 174 (134) | 47.5 (44.5) **0.26x** | 62.6 (53.7) **0.34x** |  | 47.1 (43.6) **0.26x** |
| 18821/inst-none.ts#rss | 88,632 (87,920) | 11,600 (11,600) **0.13x** | 12,512 (12,448) **0.14x** |  | 11,360 (11,360) **0.13x** |
| 18821/inst-params.ts | 170 (160) | 70.9 (60.6) **0.39x** | 72.8 (69) **0.45x** |  | 63.1 (60.6) **0.39x** |
| 18821/inst-params.ts#wall | 153 (147) | 168 (117) **0.97x** | 160 (144) **1.04x** |  | 154 (99.8) **0.95x** |
| 18821/inst-params.ts#user | 170 (160) | 70.9 (60.6) **0.39x** | 72.8 (69) **0.45x** |  | 63.1 (60.6) **0.39x** |
| 18821/inst-params.ts#rss | 88,616 (87,808) | 12,120 (12,048) **0.14x** | 12,720 (12,720) **0.14x** |  | 11,904 (11,888) **0.13x** |
| 0/hello.js | 27.2 (25.2) | 2.29 (2.01) **0.08x** | 3.29 (2.52) **0.11x** | 5.06 (4.75) **0.19x** | 2.21 (1.95) **0.08x** |
| 0/hello.js#wall | 36.3 (31.6) | 43.6 (36.5) **1.09x** | 56.3 (46.6) **1.41x** | 34.4 (16.2) **0.94x** | 38.3 (34.5) **0.98x** |
| 0/hello.js#user | 27.2 (25.2) | 2.29 (2.01) **0.08x** | 3.29 (2.52) **0.11x** | 5.06 (4.75) **0.19x** | 2.21 (1.95) **0.08x** |
| 0/hello.js#rss | 51,296 (51,264) | 4,304 (4,304) **0.08x** | 7,552 (7,552) **0.15x** | 4,672 (4,672) **0.09x** | 4,320 (4,320) **0.08x** |

## Instructions per step, arm64

| case | Node | main | facts off | old | before |
|---|---:|---:|---:|---:|---:|
| 10513/bench.ts:any | 2,017.1 | 2,944.3 | 6,316.1 | 8,166.2 |  |
| 10513/bench.ts:typed | 2,011.2 | 2,180.1 | 2,199.1 | 2,309.7 |  |
| 10513/bench.ts:am1 | 4,655.1 | 22,238.2 | 28,274.5 | 36,332.5 |  |
| 10513/small.ts:any | 1,876.9 | 1,278.3 | 6,288.0 | 8,131.4 |  |
| 10513/untyped.ts:any | 2,127.8 | 6,239.6 | 6,316.6 | 8,165.2 |  |
| 10513/untyped.ts:am1 | 4,717.4 | 22,239.3 | 28,271.3 | 36,329.9 |  |
| 10496/bench.ts:literal8 | 179.1 | 366.1 | 481.7 | 489.9 |  |
| 10496/bench.ts:overwrite8 | 179.8 | 424.3 | 459.5 | 1,326.4 |  |
| 10496/bench.ts:add8 | 563.5 | 3,038.8 | 3,058.5 | 6,965.4 |  |
| 10496/bench.ts:method_add8 | 226.1 | 6,311.4 | 6,328.0 | 31,280.2 |  |
| 10496/bench.ts:default_param_add | 8.0 | 681.1 | 697.1 | 1,034.2 |  |
| 10496/bench.ts:merge_forin | 3,665.6 | 8,841.9 | 8,975.6 | 34,345.9 |  |
| 10496/escape.js:t1 | 129.8 | 841.5 | 872.6 | 1,013.0 |  |
| 10496/escape.js:t4 | 132.3 | 1,601.4 | 1,627.5 | 2,472.3 |  |
| 10511/bench.ts:destructure | 28.3 | 13.0 | 42.0 | 21.0 |  |
| 10511/bench.ts:annotated | 29.8 | 13.0 | 42.0 | 21.0 |  |
| 10511/bench.ts:or0 | 29.8 | 13.0 | 13.0 | 16.0 |  |
| 10511/bench.ts:prop | 9.9 | 18.0 | 62.1 | 51.0 |  |
| 10511/bench.ts:bigmask | 37.4 | 46.9 | 156.0 | 94.1 |  |
| 10511/bench.ts:bigarith | 83.1 | 54.0 | 164.0 | 95.0 |  |
| 10511/untyped.ts:prop | 15.4 | 53.0 | 62.0 | 81.9 |  |
| 10511/untyped.ts:bigmask | 41.0 | 219.9 | 233.8 | 286.0 |  |
| 10505/dyn.ts:fnproto_any | 11.4 | 9.0 | 177.0 | 265.0 |  |
| 10505/dyn.ts:fn_direct | 10.7 | 9.0 | 55.0 | 14.0 |  |
| 10505/dyn.ts:hasown_call | 147.0 | 142.0 | 412.9 | 775.9 |  |
| 10505/dyn.ts:hasown_method | 113.2 | 146.0 | 419.0 | 500.8 |  |
| 10505/dyn.ts:fn_call | 91.5 | 115.1 | 128.9 | 296.0 |  |
| 10505/dyn.ts:push_any | 126.4 | 346.6 | 1,493.2 | 4,300.7 |  |
| 10505/dyn.ts:push_typed | 124.9 | 99.8 | 129.9 | 134.6 |  |
| 10505/untyped.ts:fnproto_any | 12.0 | 166.8 | 177.1 | 265.0 |  |
| 10505/untyped.ts:hasown_call | 145.8 | 285.1 | 412.9 | 776.2 |  |
| 10505/untyped.ts:hasown_method | 111.0 | 522.0 | 419.0 | 501.2 |  |
| 10505/untyped.ts:fn_call | 94.5 | 128.9 | 129.0 | 296.1 |  |
| 10505/untyped.ts:push_any | 130.2 | 1,155.2 | 1,154.7 | 1,220.1 |  |
| 10527/bench.ts:buffer | 203,583.3 | 1,308,984.5 | 1,309,967.8 | 2,072,259.8 |  |
| 10527/bench.ts:object | 87,345.4 | 77,349.5 | 76,348.0 | 424,841.4 |  |
| 10527/bench.ts:forin | 284,569.4 | 1,877,534.1 | 1,877,426.9 | 3,068,071.2 |  |
| 10515/bench.ts:u8 | 407,350.6 | 179,481.1 | 180,441.7 | 182,063.1 |  |
| 10515/bench.ts:buffer | 480,196.6 | 3,997,035.8 | 2,753,475.6 | 2,097,380.7 |  |
| 10515/bench.ts:nanoid | 532,717.2 | 6,324,904.1 | 6,323,818.1 | 3,933,726.8 |  |
| 10515/bench.ts:u8any | 538,383.9 | 8,325,076.5 | 8,946,769.6 | 7,374,320.5 |  |
| 10515/bench.ts:u16 | 485,678.7 | 157,121.1 | 158,884.1 | 157,413.3 |  |
| 10515/bench.ts:u16any | 493,199.2 | 5,768,382.0 | 6,390,572.2 | 7,537,220.5 |  |
| 10515/untyped.ts:u8any | 832,308.0 | 8,748,874.8 | 8,946,857.7 | 7,375,936.8 |  |
| 10515/untyped.ts:u16any | 1,049,806.3 | 8,586,156.1 | 8,810,977.3 | 7,557,600.4 |  |
| 10515/untyped.ts:nanoid | 785,320.8 | 6,161,456.1 | 6,324,581.8 | 3,933,432.5 |  |
| 10501/bench.ts:public | 29.9 | 22.0 | 195.0 | 124.0 |  |
| 10501/bench.ts:private | 29.3 | 150.0 | 473.1 | 1,521.2 |  |
| 10501/bench.ts:private_field_rw | 11.8 | 85.0 | 126.0 | 4,606.4 |  |
| 10501/bench.ts:private_method_call | 13.9 | 38.9 | 410.0 | 1,430.1 |  |
| 10495/bench.ts:own3 | 61.2 | 111.0 | 136.5 | 125.0 |  |
| 10495/bench.ts:absent3 | 19.6 | 563.1 | 566.1 | 1,043.1 |  |
| 10495/bench.ts:literal_absent3 | 53.2 | 292.6 | 510.7 | 631.8 |  |
| 10495/bench.ts:proto_data3 | 25.0 | 992.1 | 1,001.0 | 1,120.1 |  |
| 10495/bench.ts:lru_plain | 19.4 | 21.1 | 184.1 | 78.1 |  |
| 10495/bench.ts:lru_get_opts | 13.2 | 184.3 | 754.1 | 885.0 |  |
| 10495/bench.ts:str_length | 18.9 | 33.0 | 60.0 | 72.0 |  |
| 10495/bench.ts:str_ctor_name | 234.9 | 655.1 | 684.9 | 7,943.8 |  |
| 10495/miss.js:hit_plain | 25.6 | 12.8 | 22.0 | 30.9 |  |
| 10495/miss.js:miss_plain | 12.8 | 209.0 | 206.1 | 271.0 |  |
| 10495/miss.js:miss_class | 13.9 | 249.1 | 246.1 | 362.0 |  |
| 10495/miss.js:miss_create | 14.8 | 171.1 | 168.0 | 356.0 |  |
| 10509/args.cjs:read_arguments | 33.5 | 560.7 | 570.0 | 1,411.0 |  |
| 10509/args.cjs:read_named | 3.2 | 42.2 | 74.3 | 145.6 |  |
| 10509/args.cjs:escape_arguments | 337.5 | 1,912.8 | 4,186.3 | 10,552.5 |  |
| 10509/args.cjs:escape_rest | 357.5 | 1,729.0 | 3,851.1 | 5,435.3 |  |
| 10509/args-sloppy.cjs:read_arguments | 197.5 | 570.8 | 571.9 | 1,438.3 |  |
| 10509/args-sloppy.cjs:escape_arguments | 387.8 | 3,010.8 | 5,102.1 | 11,624.1 |  |
| 10871/fixture.js:plain | 11.9 | 13.0 | 15.0 | 12.0 |  |
| 10871/fixture.js:desc | 13.0 | 14.0 | 400.0 | 314.0 |  |
| 10871/untyped.ts:plain | 20.1 | 14.0 | 15.8 | 11.9 |  |
| 10871/untyped.ts:desc | 20.8 | 351.0 | 415.0 | 306.1 |  |
| 13139/groups.ts:g0 | 985.1 | 4,554.6 | 4,564.7 | 5,863.4 |  |
| 13139/groups.ts:g1 | 1,360.5 | 14,358.0 | 14,382.8 | 15,713.8 |  |
| 13139/groups.ts:g18 | 2,553.3 | 20,062.2 | 20,091.2 | 22,988.8 |  |
| 13139/groups.ts:test18 | 1,167.7 | 1,369.2 | 1,377.0 | 1,962.4 |  |
| 13139/groups.ts:control | 64.0 | 49.9 | 57.0 | 83.9 |  |
| 17617/bench.ts:uuid_v4 | 1,234.5 | 1,789.2 | 1,790.8 |  | 4,369.1 |
| 17617/bench.ts:read_only | 352.5 | 1,156.1 | 1,156.7 |  | 3,736.4 |
| 17617/bench.ts:hoisted | 721.2 | 1,581.1 | 1,582.2 |  | 1,593.5 |
| 17617/bench.ts:node_crypto | 713.1 | 722.4 | 722.3 |  | 721.7 |
| 17663/levels.ts:one1 | 262.6 | 297.7 | 691.2 |  | 299.8 |
| 17663/levels.ts:per1 | 279.1 | 584.7 | 2,862.9 |  | 772.5 |
| 17663/levels.ts:one4 | 803.3 | 1,077.5 | 2,329.3 |  | 1,080.1 |
| 17663/levels.ts:per4 | 798.0 | 2,674.9 | 11,763.0 |  | 3,063.9 |
| 17663/levels.ts:one8 | 1,466.6 | 2,419.7 | 5,312.9 |  | 2,418.3 |
| 17663/levels.ts:per8 | 1,479.9 | 7,401.6 | 27,499.3 |  | 8,059.3 |
| 17663/levels.ts:one16 | 2,841.7 | 6,020.3 | 12,410.9 |  | 6,019.0 |
| 17663/levels.ts:per16 | 2,836.0 | 19,014.8 | 63,323.5 |  | 24,579.3 |
| 18821/none.ts | 64,221.2 | 55,949.7 | 63,954.9 |  | 58,145.7 |
| 18821/url.ts | 68,009.0 | 58,598.5 | 63,950.7 |  | 59,629.2 |
| 18821/params.ts | 64,533.3 | 58,238.7 | 64,258.6 |  | 67,815.7 |
| 18821/newparams.ts | 64,707.0 | 58,449.7 | 64,149.3 |  | 67,898.3 |
| 18821/headers.ts | 61,980.1 | 58,252.2 | 64,204.9 |  | 61,244.3 |
| 18821/inst-none.ts | 68,694.1 | 68,493.8 | 76,059.1 |  | 69,953.4 |
| 18821/inst-params.ts | 69,015.8 | 93,745.8 | 99,309.4 |  | 94,783.9 |

## Instructions per step, x64

| case | Node | main | facts off | old | before |
|---|---:|---:|---:|---:|---:|
| 10513/bench.ts:any |  | 2,887.0 | 7,327.0 |  |  |
| 10513/bench.ts:typed |  | 2,282.0 | 2,545.0 |  |  |
| 10513/bench.ts:am1 |  | 23,854.0 | 30,829.0 |  |  |
| 10513/small.ts:any |  | 1,024.0 | 7,292.5 |  |  |
| 10513/untyped.ts:any |  | 7,099.0 | 7,327.0 |  |  |
| 10513/untyped.ts:am1 |  | 23,854.0 | 30,829.0 |  |  |
| 10496/bench.ts:literal8 |  | 275.3 | 502.0 |  |  |
| 10496/bench.ts:overwrite8 |  | 442.0 | 468.0 |  |  |
| 10496/bench.ts:add8 |  | 2,962.9 | 3,028.7 |  |  |
| 10496/bench.ts:method_add8 |  | 7,215.7 | 7,270.7 |  |  |
| 10496/bench.ts:default_param_add |  | 508.9 | 653.8 |  |  |
| 10496/bench.ts:merge_forin |  | 10,004.6 | 10,212.7 |  |  |
| 10496/escape.js:t1 |  | 594.3 | 613.8 |  |  |
| 10496/escape.js:t4 |  | 1,476.1 | 1,495.0 |  |  |
| 10511/bench.ts:destructure |  | 12.2 | 53.0 |  |  |
| 10511/bench.ts:annotated |  | 12.2 | 53.0 |  |  |
| 10511/bench.ts:or0 |  | 12.2 | 12.2 |  |  |
| 10511/bench.ts:prop |  | 20.0 | 67.0 |  |  |
| 10511/bench.ts:bigmask |  | 53.0 | 149.0 |  |  |
| 10511/bench.ts:bigarith |  | 54.0 | 154.0 |  |  |
| 10511/untyped.ts:prop |  | 60.0 | 67.0 |  |  |
| 10511/untyped.ts:bigmask |  | 221.0 | 232.0 |  |  |
| 10505/dyn.ts:fnproto_any |  | 6.5 | 182.0 |  |  |
| 10505/dyn.ts:fn_direct |  | 6.5 | 63.0 |  |  |
| 10505/dyn.ts:hasown_call |  | 157.0 | 423.0 |  |  |
| 10505/dyn.ts:hasown_method |  | 161.0 | 416.0 |  |  |
| 10505/dyn.ts:fn_call |  | 126.2 | 143.0 |  |  |
| 10505/dyn.ts:push_any |  | 355.9 | 1,394.8 |  |  |
| 10505/dyn.ts:push_typed |  | 106.9 | 134.0 |  |  |
| 10505/untyped.ts:fnproto_any |  | 172.0 | 182.0 |  |  |
| 10505/untyped.ts:hasown_call |  | 311.0 | 423.0 |  |  |
| 10505/untyped.ts:hasown_method |  | 539.0 | 416.0 |  |  |
| 10505/untyped.ts:fn_call |  | 139.0 | 143.0 |  |  |
| 10505/untyped.ts:push_any |  | 1,095.0 | 1,095.0 |  |  |
| 10527/bench.ts:buffer |  | 1,195,088.1 | 1,227,756.2 |  |  |
| 10527/bench.ts:object |  | 81,150.9 | 113,819.3 |  |  |
| 10527/bench.ts:forin |  | 1,748,337.6 | 1,748,323.3 |  |  |
| 10515/bench.ts:u8 |  | 155,937.5 | 155,974.9 |  |  |
| 10515/bench.ts:buffer |  | 4,751,707.8 | 3,834,229.2 |  |  |
| 10515/bench.ts:nanoid |  | 7,242,071.0 | 7,438,723.1 |  |  |
| 10515/bench.ts:u8any |  | 9,011,531.8 | 9,535,825.2 |  |  |
| 10515/bench.ts:u16 |  | 155,914.0 | 155,961.5 |  |  |
| 10515/bench.ts:u16any |  | 6,521,165.0 | 7,078,247.9 |  |  |
| 10515/untyped.ts:u8any |  | 9,339,228.5 | 9,535,843.0 |  |  |
| 10515/untyped.ts:u16any |  | 9,470,295.8 | 9,634,144.0 |  |  |
| 10515/untyped.ts:nanoid |  | 7,274,860.0 | 7,438,738.0 |  |  |
| 10501/bench.ts:public |  | 22.0 | 186.0 |  |  |
| 10501/bench.ts:private |  | 140.0 | 497.0 |  |  |
| 10501/bench.ts:private_field_rw |  | 96.0 | 119.0 |  |  |
| 10501/bench.ts:private_method_call |  | 41.0 | 367.0 |  |  |
| 10495/bench.ts:own3 |  | 115.0 | 128.0 |  |  |
| 10495/bench.ts:absent3 |  | 600.0 | 607.0 |  |  |
| 10495/bench.ts:literal_absent3 |  | 300.3 | 520.5 |  |  |
| 10495/bench.ts:proto_data3 |  | 1,099.0 | 1,104.0 |  |  |
| 10495/bench.ts:lru_plain |  | 21.0 | 146.0 |  |  |
| 10495/bench.ts:lru_get_opts |  | 156.4 | 743.5 |  |  |
| 10495/bench.ts:str_length |  | 32.0 | 67.0 |  |  |
| 10495/bench.ts:str_ctor_name |  | 704.0 | 729.0 |  |  |
| 10495/miss.js:hit_plain |  | 16.0 | 27.0 |  |  |
| 10495/miss.js:miss_plain |  | 219.0 | 219.0 |  |  |
| 10495/miss.js:miss_class |  | 271.0 | 271.0 |  |  |
| 10495/miss.js:miss_create |  | 172.0 | 172.0 |  |  |
| 10509/args.cjs:read_arguments |  | 579.0 | 590.1 |  |  |
| 10509/args.cjs:read_named |  | 45.6 | 71.8 |  |  |
| 10509/args.cjs:escape_arguments |  | 1,630.4 | 3,940.0 |  |  |
| 10509/args.cjs:escape_rest |  | 1,509.1 | 3,647.0 |  |  |
| 10509/args-sloppy.cjs:read_arguments |  | 574.2 | 611.5 |  |  |
| 10509/args-sloppy.cjs:escape_arguments |  | 2,692.4 | 4,717.1 |  |  |
| 10871/fixture.js:plain |  | 13.0 | 15.0 |  |  |
| 10871/fixture.js:desc |  | 8.0 | 421.0 |  |  |
| 10871/untyped.ts:plain |  | 16.0 | 18.0 |  |  |
| 10871/untyped.ts:desc |  | 368.0 | 431.0 |  |  |
| 13139/groups.ts:g0 |  | 4,476.1 | 4,490.1 |  |  |
| 13139/groups.ts:g1 |  | 15,593.9 | 15,621.3 |  |  |
| 13139/groups.ts:g18 |  | 21,660.8 | 21,693.1 |  |  |
| 13139/groups.ts:test18 |  | 1,405.1 | 1,408.1 |  |  |
| 13139/groups.ts:control |  | 51.0 | 68.1 |  |  |
| 17617/bench.ts:uuid_v4 |  | 1,695.0 | 1,697.2 |  | 4,231.6 |
| 17617/bench.ts:read_only |  | 1,168.0 | 1,168.0 |  | 3,704.6 |
| 17617/bench.ts:hoisted |  | 1,484.6 | 1,516.8 |  | 1,502.6 |
| 17617/bench.ts:node_crypto |  | 603.0 | 605.2 |  | 603.0 |
| 17663/levels.ts:one1 |  | 236.7 | 608.8 |  | 236.7 |
| 17663/levels.ts:per1 |  | 496.2 | 2,603.7 |  | 651.2 |
| 17663/levels.ts:one4 |  | 991.3 | 2,158.7 |  | 991.3 |
| 17663/levels.ts:per4 |  | 2,367.0 | 10,837.8 |  | 2,720.0 |
| 17663/levels.ts:one8 |  | 2,370.9 | 4,991.1 |  | 2,371.0 |
| 17663/levels.ts:per8 |  | 6,579.5 | 25,288.3 |  | 7,193.5 |
| 17663/levels.ts:one16 |  | 6,219.6 | 12,985.3 |  | 6,219.7 |
| 17663/levels.ts:per16 |  | 17,229.2 | 58,633.2 |  | 22,032.2 |
| 18821/none.ts |  | 39,514.2 | 47,340.3 |  | 41,688.6 |
| 18821/url.ts |  | 41,938.7 | 47,533.5 |  | 43,254.5 |
| 18821/params.ts |  | 42,189.6 | 47,800.3 |  | 50,613.9 |
| 18821/newparams.ts |  | 42,199.1 | 47,799.9 |  | 50,623.8 |
| 18821/headers.ts |  | 42,057.7 | 47,658.6 |  | 44,971.1 |
| 18821/inst-none.ts |  | 51,706.9 | 59,063.9 |  | 53,349.9 |
| 18821/inst-params.ts |  | 75,850.5 | 81,454.4 |  | 76,854.8 |
