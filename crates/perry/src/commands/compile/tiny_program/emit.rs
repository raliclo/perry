//! Minimal native entry. Only a proved program can produce its output table.
//! output.c (Windows: output_windows.ll) consumes this table without allocation
//! or managed runtime calls.
use std::fmt::Write;

use super::analysis::ProvenProgram;

/// The whole Windows program: the records and `output_windows.ll`, which holds
/// the PE entry point, so the link needs `kernel32.lib` and no C runtime.
pub(super) fn windows_llvm_ir(program: &ProvenProgram) -> String {
    let mut ir = String::from(include_str!("output_windows.ll"));
    let mut records = Vec::new();
    for (index, output) in program.outputs().iter().enumerate() {
        let bytes: String = output.bytes.iter().map(|b| format!("\\{b:02X}")).collect();
        // A console takes UTF-16; a file or a pipe takes the UTF-8 bytes.
        let text = String::from_utf8_lossy(&output.bytes);
        let units: Vec<String> = text.encode_utf16().map(|u| format!("i16 {u}")).collect();
        let (len, wide_len) = (output.bytes.len(), units.len());
        writeln!(
            ir,
            "@perry_tiny_text_{index} = private unnamed_addr constant [{len} x i8] c\"{bytes}\", align 1\n\
             @perry_tiny_wide_{index} = private unnamed_addr constant [{wide_len} x i16] [{}], align 2",
            units.join(", ")
        )
        .unwrap();
        records.push(format!(
            "%perry.tiny.output {{ i32 {}, ptr @perry_tiny_text_{index}, i64 {len}, ptr @perry_tiny_wide_{index}, i64 {wide_len} }}",
            output.fd
        ));
    }
    writeln!(
        ir,
        "@perry_tiny_outputs = private constant [{0} x %perry.tiny.output] [{1}]\n\
         @perry_tiny_count = private constant i64 {0}",
        records.len(),
        records.join(", ")
    )
    .unwrap();
    ir
}

pub(super) fn llvm_ir(program: &ProvenProgram) -> String {
    let mut ir = String::from("; Perry proven constant-string program: no managed runtime\n");
    for (index, output) in program.outputs().iter().enumerate() {
        let bytes: String = output.bytes.iter().map(|b| format!("\\{b:02X}")).collect();
        writeln!(ir, "@perry_tiny_text_{index} = private unnamed_addr constant [{} x i8] c\"{bytes}\", align 1", output.bytes.len()).unwrap();
    }
    if !program.outputs().is_empty() {
        ir.push_str("%perry.tiny.output = type { i32, ptr, i64 }\n");
        writeln!(
            ir,
            "@perry_tiny_outputs = private constant [{} x %perry.tiny.output] [",
            program.outputs().len()
        )
        .unwrap();
        for (index, output) in program.outputs().iter().enumerate() {
            let separator = if index + 1 == program.outputs().len() {
                ""
            } else {
                ","
            };
            writeln!(ir, "  %perry.tiny.output {{ i32 {}, ptr @perry_tiny_text_{index}, i64 {} }}{separator}", output.fd, output.bytes.len()).unwrap();
        }
        ir.push_str("]\ndeclare void @perry_tiny_run_output(ptr, i64)\n");
    }
    ir.push_str("define i32 @main(i32 %argc, ptr %argv) {\nentry:\n");
    if !program.outputs().is_empty() {
        writeln!(
            ir,
            "  call void @perry_tiny_run_output(ptr @perry_tiny_outputs, i64 {})",
            program.outputs().len()
        )
        .unwrap();
    }
    ir.push_str("  ret i32 0\n}\n");
    ir
}

#[cfg(test)]
mod tests {
    use super::super::analysis::analyze;
    use super::*;

    #[test]
    fn empty_entry_has_no_external_dependencies() {
        let ir = llvm_ir(&analyze("", "app.ts").unwrap());
        assert!(!ir.contains("declare "));
        assert!(!ir.contains("call "));
        assert!(ir.contains("ret i32 0"));
    }

    #[test]
    fn windows_program_declares_only_kernel32_functions() {
        let ir = windows_llvm_ir(&analyze("console.log('é🦀');", "app.ts").unwrap());
        let declared: Vec<_> = ir
            .lines()
            .filter_map(|line| line.strip_prefix("declare ")?.split_once('@'))
            .map(|(_, rest)| rest.split('(').next().unwrap())
            .collect();
        assert_eq!(
            declared,
            [
                "GetStdHandle",
                "GetConsoleMode",
                "WriteFile",
                "WriteConsoleW",
                "ExitProcess"
            ]
        );
        assert!(ir.contains(r#"[7 x i8] c"\C3\A9\F0\9F\A6\80\0A""#));
        assert!(ir.contains("[4 x i16] [i16 233, i16 55358, i16 56704, i16 10]"));
        assert!(ir.contains("@perry_tiny_count = private constant i64 1"));
        assert!(
            ir.contains("!perry.no_workers = !{!0}"),
            "no runtime interrupt poll"
        );
        let empty = windows_llvm_ir(&analyze("", "app.ts").unwrap());
        assert!(empty.contains("[0 x %perry.tiny.output] []"));
    }

    #[test]
    fn output_has_only_the_audited_native_helper_dependency() {
        let ir = llvm_ir(&analyze("console.log('a\\0%'); console.error('b');", "app.ts").unwrap());
        let declarations: Vec<_> = ir
            .lines()
            .filter(|line| line.starts_with("declare "))
            .collect();
        assert_eq!(
            declarations,
            ["declare void @perry_tiny_run_output(ptr, i64)"]
        );
        assert!(ir.contains(r#"c"\61\00\25\0A""#));
        for excluded in [
            "@js_",
            "@perry_gc",
            "mimalloc",
            "@malloc",
            "@calloc",
            "promise",
            "shadow",
            "statepoint",
        ] {
            assert!(!ir.contains(excluded), "unexpected dependency {excluded}");
        }
    }
}
