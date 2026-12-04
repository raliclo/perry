//! `LLVM_InitializeAll*` and `LLVM_InitializeNative*` are `static inline` in
//! `llvm-c/Target.h`, so `LLVM-C.dll` does not export them; llvm-sys normally
//! compiles a C shim for them, which `no-llvm-linking` skips. A C-API-only
//! install has no `Target.h` to compile that shim against, so the same bodies
//! are spelled out here over the per-target initializers the DLL does export.
//! The target list is the one scoop's LLVM package was built with.

macro_rules! per_target {
    ($export:ident: $($init:ident),* $(,)?) => {
        #[no_mangle]
        pub extern "C" fn $export() {
            extern "C" {
                $(fn $init();)*
            }
            unsafe {
                $($init();)*
            }
        }
    };
}

per_target!(LLVM_InitializeAllTargetInfos:
    LLVMInitializeAArch64TargetInfo, LLVMInitializeARMTargetInfo, LLVMInitializeBPFTargetInfo,
    LLVMInitializeNVPTXTargetInfo, LLVMInitializeRISCVTargetInfo,
    LLVMInitializeWebAssemblyTargetInfo, LLVMInitializeX86TargetInfo);
per_target!(LLVM_InitializeAllTargets:
    LLVMInitializeAArch64Target, LLVMInitializeARMTarget, LLVMInitializeBPFTarget,
    LLVMInitializeNVPTXTarget, LLVMInitializeRISCVTarget, LLVMInitializeWebAssemblyTarget,
    LLVMInitializeX86Target);
per_target!(LLVM_InitializeAllTargetMCs:
    LLVMInitializeAArch64TargetMC, LLVMInitializeARMTargetMC, LLVMInitializeBPFTargetMC,
    LLVMInitializeNVPTXTargetMC, LLVMInitializeRISCVTargetMC,
    LLVMInitializeWebAssemblyTargetMC, LLVMInitializeX86TargetMC);
per_target!(LLVM_InitializeAllAsmPrinters:
    LLVMInitializeAArch64AsmPrinter, LLVMInitializeARMAsmPrinter, LLVMInitializeBPFAsmPrinter,
    LLVMInitializeNVPTXAsmPrinter, LLVMInitializeRISCVAsmPrinter,
    LLVMInitializeWebAssemblyAsmPrinter, LLVMInitializeX86AsmPrinter);
per_target!(LLVM_InitializeAllAsmParsers:
    LLVMInitializeAArch64AsmParser, LLVMInitializeARMAsmParser, LLVMInitializeBPFAsmParser,
    LLVMInitializeRISCVAsmParser, LLVMInitializeWebAssemblyAsmParser,
    LLVMInitializeX86AsmParser);
per_target!(LLVM_InitializeAllDisassemblers:
    LLVMInitializeAArch64Disassembler, LLVMInitializeARMDisassembler,
    LLVMInitializeBPFDisassembler, LLVMInitializeRISCVDisassembler,
    LLVMInitializeWebAssemblyDisassembler, LLVMInitializeX86Disassembler);

// The `LLVMBool` return is 0 for success, as in `Target.h`.
macro_rules! native {
    ($export:ident: $($init:ident),* $(,)?) => {
        #[no_mangle]
        pub extern "C" fn $export() -> i32 {
            extern "C" {
                $(fn $init();)*
            }
            unsafe {
                $($init();)*
            }
            0
        }
    };
}

native!(LLVM_InitializeNativeTarget:
    LLVMInitializeX86TargetInfo, LLVMInitializeX86Target, LLVMInitializeX86TargetMC);
native!(LLVM_InitializeNativeAsmPrinter: LLVMInitializeX86AsmPrinter);
native!(LLVM_InitializeNativeAsmParser: LLVMInitializeX86AsmParser);
native!(LLVM_InitializeNativeDisassembler: LLVMInitializeX86Disassembler);
