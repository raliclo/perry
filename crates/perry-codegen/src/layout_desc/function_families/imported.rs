//! Functions a module constructs through an import binding
//! (`import { F } from "./f"; new F()`). Their bodies arm a run exactly as a
//! same-module `new F` arms one ([`super::constructed`]); the run's check
//! still decides each receiver, so an extra name costs only that check.

use perry_hir::ir::{Export, ImportSpecifier};
use perry_hir::{Expr, Module};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// `user_function_symbol`s of the functions some module constructs by an
/// imported name.
pub(crate) fn imported_constructed(
    modules: &[(&str, &Module)],
    reexports: &BTreeMap<(String, String), String>,
) -> BTreeSet<String> {
    let graph = Graph {
        modules,
        paths: modules
            .iter()
            .enumerate()
            .map(|(i, (p, _))| (*p, i))
            .collect(),
        reexports,
    };
    let mut out = BTreeSet::new();
    for (i, (_, hir)) in modules.iter().enumerate() {
        let mut names = BTreeSet::new();
        for body in crate::layout_families::module_bodies(hir) {
            crate::layout_families::visit_stmts(body, &mut |_| {}, &mut |e| match e {
                Expr::New { class_name, .. } => {
                    names.insert(class_name.as_str());
                }
                Expr::NewDynamic { callee, .. } | Expr::NewDynamicSpread { callee, .. } => {
                    if let Expr::ExternFuncRef { name, .. } = callee.as_ref() {
                        names.insert(name.as_str());
                    }
                }
                _ => {}
            });
        }
        for name in names {
            if let Some((m, f)) = graph.imported(i, name, &mut Vec::new()) {
                out.insert(crate::codegen::user_function_symbol(&modules[m].1.name, f));
            }
        }
    }
    out
}

struct Graph<'a> {
    modules: &'a [(&'a str, &'a Module)],
    paths: HashMap<&'a str, usize>,
    reexports: &'a BTreeMap<(String, String), String>,
}

impl<'a> Graph<'a> {
    fn target(&self, module: usize, source: &str) -> Option<usize> {
        let (path, hir) = self.modules[module];
        let resolved = hir
            .imports
            .iter()
            .find(|i| i.source == source && !i.type_only && !i.runtime_erased)
            .and_then(|i| i.resolved_path.as_deref())
            .or_else(|| {
                self.reexports
                    .get(&(path.to_string(), source.to_string()))
                    .map(String::as_str)
            })?;
        self.paths.get(resolved).copied()
    }

    /// The function the import binding `local` of `module` names.
    fn imported(
        &self,
        module: usize,
        local: &str,
        seen: &mut Vec<(usize, String)>,
    ) -> Option<(usize, &'a str)> {
        for import in &self.modules[module].1.imports {
            if import.type_only || import.runtime_erased || import.is_adopted_require {
                continue;
            }
            for spec in &import.specifiers {
                let exported = match spec {
                    ImportSpecifier::Named { imported, local: l } if l == local => {
                        imported.as_str()
                    }
                    ImportSpecifier::Default { local: l } if l == local => "default",
                    _ => continue,
                };
                return self.exported(self.target(module, &import.source)?, exported, seen);
            }
        }
        None
    }

    fn exported(
        &self,
        module: usize,
        name: &str,
        seen: &mut Vec<(usize, String)>,
    ) -> Option<(usize, &'a str)> {
        if seen.len() >= 64 || seen.iter().any(|(m, n)| *m == module && n == name) {
            return None;
        }
        seen.push((module, name.to_string()));
        let hir = self.modules[module].1;
        let found = if hir.is_commonjs_wrap() {
            None
        } else {
            self.exported_inner(module, hir, name, seen)
        };
        seen.pop();
        found
    }

    fn exported_inner(
        &self,
        module: usize,
        hir: &'a Module,
        name: &str,
        seen: &mut Vec<(usize, String)>,
    ) -> Option<(usize, &'a str)> {
        for export in &hir.exports {
            match export {
                Export::Named { local, exported } if exported == name => {
                    return self.imported(module, local, seen).or_else(|| {
                        let f = hir.functions.iter().find(|f| f.name == *local)?;
                        Some((module, f.name.as_str()))
                    });
                }
                Export::ReExport {
                    source,
                    imported,
                    exported,
                } if exported == name => {
                    return self.exported(self.target(module, source)?, imported, seen);
                }
                _ => {}
            }
        }
        if let Some(f) = hir
            .functions
            .iter()
            .find(|f| f.is_exported && f.name == name)
        {
            return Some((module, f.name.as_str()));
        }
        if name == "default" {
            return None;
        }
        hir.exports.iter().find_map(|export| match export {
            Export::ExportAll { source } => self.exported(self.target(module, source)?, name, seen),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn module(path: &str, source: &str) -> Module {
        let ast = perry_parser::parse_typescript(source, path).expect("parse fixture");
        let mut hir = perry_hir::lower_module(&ast, path, path).expect("lower fixture");
        for import in &mut hir.imports {
            import.resolved_path = Some(import.source.clone());
        }
        hir
    }

    fn symbol(hir: &Module, name: &str) -> String {
        crate::codegen::user_function_symbol(&hir.name, name)
    }

    /// A function constructed only from another module is named, through a
    /// rename, a default import and a re-export; one only called is not.
    #[test]
    fn a_cross_module_new_names_the_exporters_function() {
        let f = module(
            "/f",
            "export function F(x) { this.x = x; } export default function D() { this.d = 1; } \
             export function G(x) { this.g = x; } export function Called() { return 1; } \
             function Hidden() { this.h = 1; } export { Hidden as H };",
        );
        let bridge = module("/bridge", "export { G as Bridged } from '/f';");
        let user = module(
            "/user",
            "import D, { F as Renamed, Called, H } from '/f'; import { Bridged } from '/bridge'; \
             const xs = [1]; console.log(new Renamed(1), new D(), new Bridged(...xs), new H(), Called());",
        );
        // The exporter's own census sees none of them.
        assert!(super::super::constructed(&f).0.is_empty());
        let modules = [("/f", &f), ("/bridge", &bridge), ("/user", &user)];
        let reexports = [(("/bridge".into(), "/f".into()), "/f".into())].into();
        let got = imported_constructed(&modules, &reexports);
        let want: BTreeSet<String> = ["F", "D", "G", "Hidden"]
            .iter()
            .map(|n| symbol(&f, n))
            .collect();
        assert_eq!(got, want);
        // Without the constructing module nothing is named.
        assert!(imported_constructed(&modules[..2], &reexports).is_empty());
    }
}
