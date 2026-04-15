use regex::Regex;
use serde::Deserialize;
use swc_ecma_ast::{
    Callee, Expr, Lit, Module, ModuleDecl, ModuleItem, Pass, Stmt, VarDecl, VarDeclKind,
};
use swc_ecma_visit::{visit_mut_pass, VisitMut, VisitMutWith};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    #[serde(default = "default_macro_pattern")]
    pub macro_pattern: String,
    #[serde(default)]
    pub debug: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            macro_pattern: default_macro_pattern(),
            debug: false,
        }
    }
}

fn default_macro_pattern() -> String {
    r"[./]macro(\.c?js)?$".to_string()
}

struct SwcMacrosTransform {
    config: Config,
    filename: Option<String>,
}

impl SwcMacrosTransform {
    fn log(&self, message: &str) {
        if self.config.debug {
            eprintln!("{message}");
        }
    }
}

impl VisitMut for SwcMacrosTransform {
    fn visit_mut_module(&mut self, module: &mut Module) {
        module.visit_mut_children_with(self);

        let pattern = Regex::new(&self.config.macro_pattern).expect(
            "swc-plugin-macros: invalid `macroPattern` regex. Default is [./]macro(\\.c?js)?$",
        );

        let mut macro_sources = Vec::new();

        for item in &module.body {
            match item {
                ModuleItem::ModuleDecl(ModuleDecl::Import(import_decl)) => {
                    let src = import_decl.src.value.to_string_lossy().to_string();
                    if pattern.is_match(&src) {
                        macro_sources.push(src);
                    }
                }
                ModuleItem::Stmt(Stmt::Decl(swc_ecma_ast::Decl::Var(VarDecl {
                    kind: VarDeclKind::Const | VarDeclKind::Let | VarDeclKind::Var,
                    decls,
                    ..
                }))) => {
                    for decl in decls {
                        let Some(init) = &decl.init else {
                            continue;
                        };
                        let Expr::Call(call_expr) = init.as_ref() else {
                            continue;
                        };
                        let Callee::Expr(callee_expr) = &call_expr.callee else {
                            continue;
                        };
                        let Expr::Ident(ident) = callee_expr.as_ref() else {
                            continue;
                        };
                        if ident.sym != "require" {
                            continue;
                        }
                        let Some(first_arg) = call_expr.args.first() else {
                            continue;
                        };
                        let Expr::Lit(Lit::Str(str_lit)) = first_arg.expr.as_ref() else {
                            continue;
                        };
                        let src = str_lit.value.to_string_lossy().to_string();
                        if pattern.is_match(&src) {
                            macro_sources.push(src);
                        }
                    }
                }
                _ => {}
            }
        }

        if macro_sources.is_empty() {
            return;
        }

        let filename = self.filename.as_deref().unwrap_or("<unknown-file>");
        self.log(&format!(
            "swc-plugin-macros: detected macro imports in {filename}: {}",
            macro_sources.join(", ")
        ));

        panic!(
            "swc-plugin-macros: Found macro imports ({}) in \"{}\". \
Full macro execution compatibility with babel-plugin-macros is not implemented yet in this MVP. \
Next step: add JS macro module resolution + execution bridge.",
            macro_sources.join(", "),
            filename
        );
    }
}

pub fn swc_plugin_macros(config: &Config, filename: Option<&str>) -> impl Pass {
    visit_mut_pass(SwcMacrosTransform {
        config: config.clone(),
        filename: filename.map(ToOwned::to_owned),
    })
}
