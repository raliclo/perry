"""The cases. (issue, file, variants, N, how the output is read, source, arms)
source: V = verbatim from the issue, C = from a comment of the issue, R = reconstructed, S = verbatim but with the amount of work as an argument, U = our untyped copy.
read: ms = "checksum=X ms=Y"; bench = one BENCH line with phases; json = one line with ms_per_run; table = "label  12.3 ms|ns"; proc = whole process.
N is larger than in the issue where Node's loop took only a few ms there: that favours Node, whose compiled code then dominates."""
M = 1_000_000
ALL = 'main,nofacts,old'      # old = the release v0.5.1665
NEW = 'main,nofacts,before'   # before = main at 3e5c4b35ee6, just before the fixes of 2026-12-29
CASES = [
    (14978, 'bench.ts', '', 0, 'bench', 'V', ALL), (14978, 'scaled.ts', '', 2, 'bench', 'S', ALL),
    (14976, 'bench.ts', '', 0, 'bench', 'V', ALL), (14976, 'scaled.ts', '', 2, 'bench', 'S', ALL),
    (14977, 'bench.ts', '', 0, 'bench', 'V', ALL), (14977, 'scaled.ts', '', 2, 'bench', 'S', ALL),
    (14973, 'bench.ts', 'HEAP=view HEAP=owned', 0, 'bench', 'V', ALL), (14973, 'scaled.ts', '', 2, 'bench', 'S', ALL),
    (10513, 'bench.ts', 'any typed am1', 800_000, 'ms', 'V', ALL),
    (10513, 'small.ts', 'any', 800_000, 'ms', 'R', ALL), (10513, 'untyped.ts', 'any am1', 400_000, 'ms', 'U', ALL),
    (10496, 'bench.ts', 'literal8 overwrite8 add8 method_add8', 1 * M, 'ms', 'V', ALL),
    (10496, 'bench.ts', 'default_param_add', 20 * M, 'ms', 'V', ALL), (10496, 'bench.ts', 'merge_forin', 200_000, 'ms', 'V', ALL),
    (10496, 'escape.js', 't1 t4', 4 * M, 'ms', 'C', ALL),
    (10511, 'bench.ts', 'destructure annotated or0 prop bigmask bigarith', 20 * M, 'ms', 'V', ALL),
    (10511, 'untyped.ts', 'prop bigmask', 10 * M, 'ms', 'U', ALL),
    (10505, 'dyn.ts', 'fnproto_any fn_direct', 40 * M, 'ms', 'V', ALL),
    (10505, 'dyn.ts', 'hasown_call hasown_method fn_call push_any push_typed', 8 * M, 'ms', 'V', ALL),
    (10505, 'untyped.ts', 'fnproto_any hasown_call hasown_method fn_call push_any', 8 * M, 'ms', 'U', ALL),
    (10527, 'bench.ts', 'buffer object forin', 5_000, 'ms', 'V', ALL),
    (10515, 'bench.ts', 'u8 buffer nanoid u8any u16 u16any', 1_000, 'ms', 'V', ALL),
    (10515, 'untyped.ts', 'u8any u16any nanoid', 1_000, 'ms', 'U', ALL),
    (10501, 'bench.ts', 'public private private_field_rw private_method_call', 20 * M, 'ms', 'V', ALL),
    (10495, 'bench.ts', 'own3 absent3 literal_absent3 proto_data3 lru_plain lru_get_opts str_length str_ctor_name', 10 * M, 'ms', 'V', ALL),
    (10495, 'miss.js', 'hit_plain miss_plain miss_class miss_create', 10 * M, 'ms', 'C', ALL),
    (10509, 'args.cjs', 'read_arguments read_named', 5 * M, 'ms', 'V', ALL), (10509, 'args.cjs', 'escape_arguments escape_rest', 1 * M, 'ms', 'V', ALL),
    (10509, 'args-sloppy.cjs', 'read_arguments escape_arguments', 1 * M, 'ms', 'S', ALL),
    (10871, 'fixture.js', 'plain desc', 40 * M, 'ms', 'C', ALL), (10871, 'untyped.ts', 'plain desc', 10 * M, 'ms', 'U', ALL),
    (10166, 'regex-test-literal.ts', '100 1000 10000 100000 1000000', 0, 'json', 'V', ALL),
    (10166, 'regex-test-literal-unicode.ts', '100 1000 10000 100000 1000000', 0, 'json', 'V', ALL),
    (10166, 'standalone.ts', '', 0, 'table', 'V', ALL),
    (10166, 'semantics.js', '', 0, 'proc', 'R', ALL),
    (10166, 'semantics-patched.js', '', 0, 'proc', 'R', ALL),
    (13139, 'bigreg.ts', '', 0, 'proc', 'V', ALL), (13139, 'groups.ts', 'g0 g1 g18 test18 control', 300_000, 'ms', 'R', ALL),
    (17617, 'bench.ts', 'uuid_v4 read_only hoisted node_crypto', 2 * M, 'ms', 'V', NEW),
    (17663, 'modules.ts', '', 0, 'table', 'V', NEW), (17663, 'levels.ts', 'one1 per1 one4 per4 one8 per8 one16 per16', 2 * M, 'ms', 'R', NEW),
    (18821, 'none.ts', '', 10_000, 'proc', 'V', NEW), (18821, 'url.ts', '', 10_000, 'proc', 'R', NEW), (18821, 'params.ts', '', 10_000, 'proc', 'V', NEW),
    (18821, 'newparams.ts', '', 10_000, 'proc', 'R', NEW), (18821, 'headers.ts', '', 10_000, 'proc', 'R', NEW),
    (18821, 'inst-none.ts', '', 10_000, 'proc', 'U', NEW), (18821, 'inst-params.ts', '', 10_000, 'proc', 'U', NEW),
    (0, 'hello.js', '', 0, 'proc', 'R', 'main,nofacts,old,before'),   # start-up alone
]
