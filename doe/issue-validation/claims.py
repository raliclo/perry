"""What each issue claims or asks for, and the limit that decides it. Written before the first CI result.

(issue, claim, kind, case, other case or None, limit, build)   build: main = default build, nofacts = compiled with --facts off
  node  Perry's time / Node's time                     <= limit
  self  Perry's time of the case / of the other case   <= limit
  isn   Perry's instructions per step, case / other    <= limit
  abs   Perry's instructions per step                  <= limit
  arms  Perry's time, default build / --facts off          <= limit
  same  the output equals Node's
  open  cannot be decided by these programs; it keeps the issue from SOLVED
D = no criterion in the issue, so the default 1.25x Node. T = a target written in the issue or its comments."""
D = 1.25
C = []
def add(issue, text, kind, case=None, other=None, limit=None, build='main'): C.append((issue, text, kind, case, other, limit, build))
def both(issue, text, *a):   # the issue has a row for each build
    add(issue, text, *a); add(issue, text + ', facts off', *a, build='nofacts')

for p in ('wall', 'build', 'events', 'derive_sets'): both(14978, f'{p} (default limit)', 'node', '14978/bench.ts#' + p, None, D)
for p in ('wall', 'read_dispatch', 'spread_reduce', 'enumerate'): both(14976, f'{p} (default limit)', 'node', '14976/bench.ts#' + p, None, D)
for p in ('wall', 'build_live', 'churn'): both(14977, f'{p} (default limit)', 'node', '14977/bench.ts#' + p, None, D)
add(14977, 'facts do not make churn slower: facts on / facts off', 'arms', '14977/bench.ts#churn', None, 1.05)
for h in ('view', 'owned'):
    for p in ('wall', 'utf8_encode'): both(14973, f'HEAP={h} {p} (default limit)', 'node', f'14973/bench.ts:HEAP={h}#{p}', None, D)

b = '10513/bench.ts:'
add(10513, 'any within 2x of typed', 'self', b + 'any', b + 'typed', 2); add(10513, 'any within 2x of Node', 'node', b + 'any', None, 2)
add(10513, 'any at most 35 instructions per element operation (152 per step)', 'abs', b + 'any', None, 35 * 152); add(10513, 'am1 within 3x of Node', 'node', b + 'am1', None, 3)
b = '10496/bench.ts:'
add(10496, 'add8 within 3x of literal8', 'isn', b + 'add8', b + 'literal8', 3); add(10496, 'method_add8 within 3x of literal8', 'isn', b + 'method_add8', b + 'literal8', 3)
add(10496, 'default_param_add at most 500 instructions', 'abs', b + 'default_param_add', None, 500)
b = '10511/bench.ts:'
for v in ('destructure', 'annotated', 'prop'): add(10511, f'{v} within 2x of or0', 'isn', b + v, b + 'or0', 2)
for v in ('destructure', 'annotated', 'prop', 'bigmask'): add(10511, f'{v} within 2x of Node', 'node', b + v, None, 2)
add(10511, 'no regression on node-forge, big.js, bignumber.js, decimal.js and nanoid (package suite, not run here)', 'open')
b = '10505/dyn.ts:'
add(10505, 'fnproto_any within 2x of fn_direct', 'isn', b + 'fnproto_any', b + 'fn_direct', 2); add(10505, 'fnproto_any at most 500 instructions', 'abs', b + 'fnproto_any', None, 500)
add(10505, 'fn_call within 3x of fn_direct', 'isn', b + 'fn_call', b + 'fn_direct', 3); add(10505, 'push_any within 2x of push_typed', 'isn', b + 'push_any', b + 'push_typed', 2)
b = '10527/bench.ts:'
add(10527, 'buffer within 1.5x of object', 'self', b + 'buffer', b + 'object', 1.5); add(10527, 'object within 3x of Node', 'node', b + 'object', None, 3)
add(10527, "mysql2's MockBuffer below 3 % of the CPU time (needs a MySQL server)", 'open')
b = '10515/bench.ts:'
add(10515, 'u8 at most the instructions of u16', 'isn', b + 'u8', b + 'u16', 1.0); add(10515, 'buffer at most the instructions of u16', 'isn', b + 'buffer', b + 'u16', 1.0)
add(10515, 'u8 at most 150 instructions per element (32,768 per step)', 'abs', b + 'u8', None, 150 * 32768)
add(10515, 'u8any about equal to u16any', 'isn', b + 'u8any', b + 'u16any', D); add(10515, 'nanoid refill within 3x of Node', 'node', b + 'nanoid', None, 3)
b = '10501/bench.ts:'
add(10501, 'private within 2x of public', 'isn', b + 'private', b + 'public', 2); add(10501, 'private at most 500 instructions', 'abs', b + 'private', None, 500)
add(10501, 'private_field_rw at most 200 instructions', 'abs', b + 'private_field_rw', None, 200); add(10501, 'private_method_call at most 300 instructions', 'abs', b + 'private_method_call', None, 300)
add(10501, 'lru-cache and redis below their 2026-09-26 cost (package suite, not run here)', 'open')
b = '10495/bench.ts:'
for v in ('absent3', 'literal_absent3'): add(10495, f'{v} within 3x of own3', 'isn', b + v, b + 'own3', 3)
add(10495, 'proto_data3 at most 500 instructions', 'abs', b + 'proto_data3', None, 500); add(10495, 'lru_get_opts within 5x of lru_plain', 'isn', b + 'lru_get_opts', b + 'lru_plain', 5)
add(10495, 'str_ctor_name at most 1,000 instructions', 'abs', b + 'str_ctor_name', None, 1000)
b = '10509/args.cjs:'
add(10509, 'read_arguments within 2x of read_named', 'isn', b + 'read_arguments', b + 'read_named', 2); add(10509, 'escape_arguments within 1.5x of escape_rest', 'isn', b + 'escape_arguments', b + 'escape_rest', 1.5)
add(10509, 'no side-table entries for strict escaping objects; no regression in five packages (not run here)', 'open')
b = '10871/fixture.js:'
add(10871, 'desc within 1.1x of plain', 'isn', b + 'desc', b + 'plain', 1.1)
for v in ('plain', 'desc'): add(10871, f'{v} within 2x of Node', 'node', b + v, None, 2)
add(10871, 'no regression on node-forge, commander, decimal.js and big.js (package suite, not run here)', 'open')
for f, limits in (('regex-test-literal', (4.8, 5.1, 5.3, 5.5, 5.4)), ('regex-test-literal-unicode', (4.8, 5.5, 5.3, 5.4, 5.5))):
    for n, l in zip((100, 1000, 10000, 100000, 1000000), limits): add(10166, f'{f} n={n:,}: the ratio to Node of the old engine', 'node', f'10166/{f}.ts:{n}', None, l)
b = '10166/standalone.ts#test '
add(10166, 'standalone, literal in the loop: the ratio to Node of the old engine', 'node', b + 'literal-in-loop 1M ok', None, 1.47)
add(10166, 'standalone, hoisted: the ratio to Node of the old engine', 'node', b + 'hoisted regex 1M ok', None, 2.63)
add(10166, 'the literal form within 2x of the hoisted form (the issue says "a small constant")', 'self', b + 'literal-in-loop 1M ok', b + 'hoisted regex 1M ok', 2)
add(10166, 'semantics: lastIndex, subclass, own exec, conversion of the argument', 'same', '10166/semantics.js')
add(10166, 'semantics: a replaced RegExp.prototype.exec is seen', 'same', '10166/semantics-patched.js')
add(13139, 'the program of the issue, 18 groups, user time of the process (default limit)', 'node', '13139/bigreg.ts', None, D)
for g in ('g0', 'g1', 'g18'): add(13139, f'{g} (default limit)', 'node', '13139/groups.ts:' + g, None, D)
b = '17617/bench.ts:'
add(17617, 'uuid_v4 within 3x of Node (target of #10523)', 'node', b + 'uuid_v4', None, 3); add(17617, 'read_only within 3x of Node (the same target, for the read alone)', 'node', b + 'read_only', None, 3)
for v in ('hoisted', 'node_crypto'): add(17617, f'{v} within 2x of Node (target of #10523 for the call)', 'node', b + v, None, 2)
b = '17663/modules.ts#'
for k in ('no parent, same module', 'no parent, other module', 'with parent, same module', 'with parent, own modules'): add(17663, k + ' (default limit)', 'node', b + k, None, D)
add(17663, 'no parent: other module as fast as the same module (1.25x)', 'self', b + 'no parent, other module', b + 'no parent, same module', D)
add(17663, 'with parent: own modules as fast as the same module (1.25x)', 'self', b + 'with parent, own modules', b + 'with parent, same module', D)
for n in (1, 4, 8, 16): add(17663, f'{n} levels: one file per class as fast as one file (1.25x)', 'self', f'17663/levels.ts:per{n}', f'17663/levels.ts:one{n}', D)
for v in ('url', 'params', 'newparams', 'headers'): add(18821, f'object literals after {v}: at most 3 % more instructions than without', 'isn', f'18821/{v}.ts', '18821/none.ts', 1.03)
add(18821, 'class instances after params: at most 3 % more instructions than without', 'isn', '18821/inst-params.ts', '18821/inst-none.ts', 1.03)
