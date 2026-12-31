"""groups.py: one group for every sampled function, by the function's own name (no callers), first match wins.
So the group says what kind of code ran, not who asked for it: memory copies and malloc stand apart."""
import re

def plain(n):
    """The readable part of a mangled Rust name."""
    if not n.startswith("_R"): return n
    n = re.sub(r"Cs[0-9A-Za-z]+_(?=\d)", "", n[2:]); out, i = [], 0
    while i < len(n):
        m = re.match(r"(\d+)_?", n[i:])
        if m:
            k = i + len(m[0]); w = n[k:k + int(m[1])]
            if len(w) == int(m[1]) and re.match(r"^[A-Za-z_]\w*$", w): out.append(w); i = k + len(w); continue
            i += len(m[1]); continue
        i += 1
    return "::".join(out)

PERRY = [
 ("compiled JavaScript", r"^(perry_(closure|fn|method|mod|static)_|main$|_?perry_user)|_js__|_cjs__|_mjs__"),
 ("GC", r"(^|::)gc::|js_gc_|gc_collect|safepoint|barrier|remember|nursery|copied_minor|statepoint"),
 ("allocation, memory copies", r"(^|::)arena::|^(mi_|_mi_|malloc|free|calloc|realloc|cfree)|__(mem|str)\w+|^mem(cpy|move|set|cmp)|__wrap_|alloc::(alloc|raw)|gc_malloc"),
 ("JSON", r"(^|::)json|js_json"),
 ("streams", r"streams::|readable_stream|transform_stream|writable_stream|node_stream|event_emitter|events::|event_target|abort"),
 ("http, net, event loop", r"perry_ext_http|perry_ext_net|turnloop|event_loop|event_pump|js_node_http|js_run_stdlib|(^|::)timer|httparse|epoll|perry_http|(^|::)net::|perry_stdlib::fetch|(^|::)fetch|js_headers|js_request|js_response|(^|::)url::|js_url|url_search"),
 ("promises, microtasks", r"(^|::)promise|js_promise|js_async|async_|microtask|js_await|generator|next_tick"),
 ("Buffer, typed arrays, encoding", r"(^|::)buffer|js_buffer|typedarray|typed_array|js_uint8array|text_encoder|text_decoder|dispatch_builtin_buffer|array_buffer|data_view|utf8"),
 ("regular expressions", r"regex|perex|js_regexp"),
 ("numbers and dates", r"parse_int|parse_float|(^|::)date::|js_date|jsvalue_to_number|js_rel_|js_number|numbers::|dec2flt|js_math"),
 ("strings", r"js_string|string_methods|(^|::)string|dynamic_add|js_str|to_string|boxed_text|intern|charcode"),
 ("calls and closures", r"native_call|call_method|method_lookup|js_method|js_call|(^|::)closure|js_closure|arguments|apply|abi_tramp|js_function|receiver|instanceof|construct|js_new|js_class|class_registry|class_value|perry_family|probe_family|js_box|scope|exception|trap|js_throw|js_eh"),
 ("property reads", r"get_field|object_get|dyn_index_get|get_keyed|ic_miss|in_operator|has_own|has_property|js_global|own_miss|inherited|accessor|named_get|builtin_get|probe_get|owned_get|bag_first_get|keys_find|keys_lookup|own_key|name_eq|native_payload|js_perry_payload|gc_header|native_get|property_id|layout_probe"),
 ("property writes, shapes, objects", r"put_value|perry_store|store_or_put|dyn_index_set|object_set|store_|probe_set|object_literal|birth|object_alloc|shape|canonical_keys|transition|define_propert|key_add|spread|object_assign|object_(keys|entries|values|rest)|for_in|object_delete|(^|::)object::|js_object"),
 ("arrays, maps, sets", r"js_array|(^|::)array|js_bm_|iterator|js_iter|js_for_of|(^|::)map|(^|::)set|js_map|js_set|weak"),
]
NODE = [
 ("GC", r"Scaveng|MarkCompact|Heap::|Sweep|Marking|::Heap|Evacuat|RecordWrite|WriteBarrier|cppgc|Ephemeron|Safepoint"),
 ("JIT compiler", r"compiler::|maglev|turboshaft|Turbofan|interpreter::Bytecode|Parser|Compiler|baseline::|RegisterAllocat|Deoptimiz"),
 ("JSON", r"Json|JSON"),
 ("streams", r"node:internal/(streams|webstreams|event_target|abort)|node:(events|stream)|Stream(Base|Req|Resource)|LibuvStream"),
 ("http, net, event loop", r"node:(_http|http|net|internal/(http|url|timers|net|deps/undici|dns))|node:(timers|url)|llhttp|uv_|uv__|HTTPParser|http_parser|node::http|TCPWrap|ada::|epoll"),
 ("promises, microtasks", r"Promise|Await|AsyncFunction|Microtask|Generator|node:internal/(process/task_queues|async|process/promises)|AsyncWrap|InternalCallbackScope"),
 ("Buffer, typed arrays, encoding", r"node:(buffer|internal/(buffer|encoding|util/types))|TypedArray|ArrayBuffer|node::Buffer|Utf8|simdutf|DataView|StringBytes"),
 ("regular expressions", r"RegExp|Irregexp|REGEXP"),
 ("numbers and dates", r"ParseInt|ParseFloat|Strtod|fast_float|Date|MakeDay|MakeTime|StringToInt|parseDate"),
 ("strings", r"String|Cons|SubString|Builtins_Number|dtoa|DoubleTo"),
 ("allocation, memory copies", r"^(malloc|free|calloc|realloc|cfree|_int_|operator (new|delete))|__(mem|str)\w+|^mem(cpy|move|set|cmp)|Allocat|Zone"),
 ("compiled JavaScript", r"^(JS:|LazyCompile:|Function:|Script:|Eval:)"),
 ("property writes, shapes, objects", r"Store|Grow|Transition|SetProperty|SetNamed|DefineProp|DefineKeyed|DefineNamed|CreateDataProp|CopyDataProp|CloneObject|ObjectAssign|ObjectKeys|ObjectEntries|ForIn|DeleteProp|KeyAccum|FastNewObject|CreateObject"),
 ("property reads", r"Load|GetProperty|HasProperty|HasOwn|LookupIterator|TryGet|HasIC|KeyedHas"),
 ("arrays, maps, sets", r"Array|Iterat|FastElements|Map|Set|OrderedHash|Weak"),
 ("calls and closures", r"Call|Apply|Arguments|Bind|Trampoline|Interpreter|Baseline|CEntry|Construct|Closure|Context|Throw|InstanceOf|Handler"),
]
PERRY, NODE = ([(g, re.compile(r)) for g, r in t] for t in (PERRY, NODE))

def group(key, node):
    """key: 'file<TAB>function', as measure.py writes it."""
    dso, name = key.split("\t", 1); name = plain(name)
    if "kernel" in dso or "vdso" in dso or dso.endswith(".ko") or dso.startswith("[") or re.match(r"(__)?(send|recv|read|write|epoll_|libc_write|GI___libc_(read|write))", name): return "kernel (sockets, polling, clock)"
    return next((g for g, r in (NODE if node else PERRY) if r.search(name)), "other")
