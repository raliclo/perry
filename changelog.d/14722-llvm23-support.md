- **Building against LLVM 23.** Perry builds and compiles native programs
  against LLVM 23 (llvm-sys 231, inkwell `llvm23-1`). LLVM 23 removed the
  `default<Os>`/`default<Oz>` pipelines, which aborted every native compile at
  Perry's default `-Os`; size levels now run `default<O2>` over the
  `optsize`/`minsize` attributes Perry already writes. The cold-path,
  stack-check and native-home passes recognise LLVM 23's split
  `UncondBr`/`CondBr` opcodes. The build refuses an llvm-sys whose bound LLVM
  major differs from the LLVM it found, instead of linking the two.
