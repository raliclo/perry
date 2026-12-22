; Perry proven constant-string program for Windows: no managed runtime, no C runtime.
; The host needs no C compiler, so this helper is LLVM IR and not C (output.c).
;
; Node's console writes to files and pipes are blocking on Windows (libuv sets a
; stdout or stderr pipe to blocking mode), so each record is written whole, in
; source order. A console takes UTF-16 through WriteConsoleW, which does not
; depend on the console code page. A failed write ends its record: console
; ignores write errors.
%perry.tiny.output = type { i32, ptr, i64, ptr, i64 }

; No worker can exist, so the loops need no interrupt poll, which would call the runtime.
!perry.no_workers = !{!0}
!0 = !{}

declare ptr @GetStdHandle(i32)
declare i32 @GetConsoleMode(ptr, ptr)
declare i32 @WriteFile(ptr, ptr, i32, ptr, ptr)
declare i32 @WriteConsoleW(ptr, ptr, i32, ptr, ptr)
declare void @ExitProcess(i32)

define void @perry_tiny_start() {
entry:
  %mode = alloca i32
  %written = alloca i32
  %count = load i64, ptr @perry_tiny_count
  br label %next

next:
  %index = phi i64 [ 0, %entry ], [ %following, %advance ]
  %more = icmp ult i64 %index, %count
  br i1 %more, label %record, label %exit

exit:
  call void @ExitProcess(i32 0)
  unreachable

record:
  %output = getelementptr %perry.tiny.output, ptr @perry_tiny_outputs, i64 %index
  %fd = load i32, ptr %output
  %which = sub i32 -10, %fd ; STD_OUTPUT_HANDLE is -11, STD_ERROR_HANDLE is -12
  %handle = call ptr @GetStdHandle(i32 %which)
  %has_mode = call i32 @GetConsoleMode(ptr %handle, ptr %mode)
  %console = icmp ne i32 %has_mode, 0
  %bytes.at = getelementptr %perry.tiny.output, ptr %output, i64 0, i32 1
  %len.at = getelementptr %perry.tiny.output, ptr %output, i64 0, i32 2
  %wide.at = getelementptr %perry.tiny.output, ptr %output, i64 0, i32 3
  %wide_len.at = getelementptr %perry.tiny.output, ptr %output, i64 0, i32 4
  %bytes = load ptr, ptr %bytes.at
  %len = load i64, ptr %len.at
  %wide = load ptr, ptr %wide.at
  %wide_len = load i64, ptr %wide_len.at
  br i1 %console, label %wide.loop, label %byte.loop

byte.loop:
  %at = phi i64 [ 0, %record ], [ %at.next, %byte.wrote ]
  %left = sub i64 %len, %at
  %done = icmp eq i64 %left, 0
  br i1 %done, label %advance, label %byte.write

byte.write:
  %from = getelementptr i8, ptr %bytes, i64 %at
  %left32 = trunc i64 %left to i32 ; at most 1 MiB (analysis::MAX_BYTES)
  store i32 0, ptr %written
  %ok = call i32 @WriteFile(ptr %handle, ptr %from, i32 %left32, ptr %written, ptr null)
  br label %byte.wrote

byte.wrote:
  %n = load i32, ptr %written
  %n64 = zext i32 %n to i64
  %at.next = add i64 %at, %n64
  %failed = icmp eq i32 %ok, 0
  %stuck = icmp eq i32 %n, 0
  %stop = or i1 %failed, %stuck
  br i1 %stop, label %advance, label %byte.loop

wide.loop:
  %wide.pos = phi i64 [ 0, %record ], [ %wide.pos.next, %wide.wrote ]
  %wide.left = sub i64 %wide_len, %wide.pos
  %wide.done = icmp eq i64 %wide.left, 0
  br i1 %wide.done, label %advance, label %wide.write

; One console write takes a limited buffer: 8192 units, or 8191 when the cut
; would split a surrogate pair.
wide.write:
  %wide.from = getelementptr i16, ptr %wide, i64 %wide.pos
  %long = icmp ugt i64 %wide.left, 8192
  br i1 %long, label %wide.cut, label %wide.call

wide.cut:
  %last.at = getelementptr i16, ptr %wide.from, i64 8191
  %last = load i16, ptr %last.at
  %last.kind = and i16 %last, -1024
  %splits = icmp eq i16 %last.kind, -10240 ; 0xD800
  %cut = select i1 %splits, i64 8191, i64 8192
  br label %wide.call

wide.call:
  %units = phi i64 [ %wide.left, %wide.write ], [ %cut, %wide.cut ]
  %units32 = trunc i64 %units to i32
  store i32 0, ptr %written
  %wide.ok = call i32 @WriteConsoleW(ptr %handle, ptr %wide.from, i32 %units32, ptr %written, ptr null)
  br label %wide.wrote

wide.wrote:
  %wide.n = load i32, ptr %written
  %wide.n64 = zext i32 %wide.n to i64
  %wide.pos.next = add i64 %wide.pos, %wide.n64
  %wide.failed = icmp eq i32 %wide.ok, 0
  %wide.stuck = icmp eq i32 %wide.n, 0
  %wide.stop = or i1 %wide.failed, %wide.stuck
  br i1 %wide.stop, label %advance, label %wide.loop

advance:
  %following = add i64 %index, 1
  br label %next
}
