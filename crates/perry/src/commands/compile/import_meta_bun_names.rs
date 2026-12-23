//! Which programs have Bun's `import.meta.dir`, `file` and `path` (#17789).

use super::collect_modules::feature_detect::module_uses_bun;
use super::CompilationContext;

/// Give the program the names if one of its modules uses Bun. Returns whether
/// a module was lowered without them, so that the program must be lowered
/// again. The modules are only searched when one of them could have read a
/// name.
pub(super) fn settle(ctx: &mut CompilationContext) -> bool {
    if ctx.import_meta_bun_names
        || !ctx.import_meta_bun_names_missed
        || !ctx.native_modules.values().any(module_uses_bun)
    {
        return false;
    }
    ctx.import_meta_bun_names = true;
    true
}
