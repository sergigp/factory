//! The workspace's Rust sources, parsed, for the conventions' rules.
//!
//! Every crate is walked from its roots (`src/lib.rs`, `src/main.rs`,
//! `tests/*.rs`) through its `mod` declarations, so a file knows whether it
//! is compiled only for tests (`#[cfg(test)] mod tests;`, a crate's `tests/`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use syn::{Attribute, Item, Meta};

/// One parsed Rust file.
pub struct SourceFile {
    /// The path from the workspace's root, with `/`.
    pub path: String,
    /// The whole file is compiled only for tests.
    pub test: bool,
    pub ast: syn::File,
}

impl SourceFile {
    /// A file from text, for the rules' own tests.
    pub fn parse(path: &str, test: bool, code: &str) -> SourceFile {
        SourceFile {
            path: path.to_string(),
            test,
            ast: syn::parse_file(code).expect("the rule test's code parses"),
        }
    }
}

/// One place that breaks a rule.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Violation {
    pub path: String,
    /// The smallest named thing that holds it: `Type::method`, `function`,
    /// `Trait`, or `-` at the top of the file.
    pub unit: String,
    pub line: usize,
    pub message: String,
}

impl Violation {
    /// How the rule's baseline names it.
    pub fn key(&self) -> String {
        format!("{} {}", self.path, self.unit)
    }
}

pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// Every Rust file of the workspace's crates, parsed (syn's trees are not
/// `Sync`, so each rule parses its own).
pub fn workspace() -> Vec<SourceFile> {
    {
        let root = workspace_root();
        let mut found = BTreeMap::new();
        for krate in [
            "crates/factory-core",
            "crates/factory-server",
            "crates/factory-cli",
            "apps/desktop/src-tauri",
        ] {
            let dir = root.join(krate);
            for main in ["src/lib.rs", "src/main.rs"] {
                if dir.join(main).exists() {
                    walk(&root, &dir.join(main), false, &mut found);
                }
            }
            if let Ok(entries) = fs::read_dir(dir.join("tests")) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let main = if path.is_dir() {
                        path.join("main.rs")
                    } else {
                        path
                    };
                    if main.extension().is_some_and(|ext| ext == "rs") && main.exists() {
                        walk(&root, &main, true, &mut found);
                    }
                }
            }
        }
        found.into_values().collect()
    }
}

fn walk(root: &Path, file: &Path, test: bool, found: &mut BTreeMap<PathBuf, SourceFile>) {
    if found.contains_key(file) {
        return;
    }
    let code = fs::read_to_string(file).unwrap_or_else(|err| panic!("{}: {err}", file.display()));
    let ast = syn::parse_file(&code).unwrap_or_else(|err| panic!("{}: {err}", file.display()));
    // A `mod x;` of `a/b.rs` is `a/b/x.rs`; of `a/mod.rs`, `lib.rs` or `main.rs`, `a/x.rs`.
    let stem = file.file_stem().unwrap().to_str().unwrap();
    let dir = if ["mod", "lib", "main"].contains(&stem) {
        file.parent().unwrap().to_path_buf()
    } else {
        file.with_extension("")
    };
    let mut children = Vec::new();
    for item in &ast.items {
        if let Item::Mod(module) = item
            && module.content.is_none()
        {
            let name = module.ident.to_string();
            let child = [
                dir.join(format!("{name}.rs")),
                dir.join(&name).join("mod.rs"),
            ]
            .into_iter()
            .find(|path| path.exists())
            .unwrap_or_else(|| panic!("{}: no file for `mod {name};`", file.display()));
            children.push((child, test || is_test_only(&module.attrs)));
        }
    }
    let path = file
        .strip_prefix(root)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");
    found.insert(file.to_path_buf(), SourceFile { path, test, ast });
    for (child, test) in children {
        walk(root, &child, test, found);
    }
}

/// `#[cfg(test)]`, `#[cfg(any(test, feature = "test-support"))]`,
/// `#[cfg(all(test, …))]`: compiled for tests, or for other crates' tests.
pub fn is_test_only(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && matches!(&attr.meta, Meta::List(list) if mentions_test(list.tokens.clone()))
    })
}

/// `test` in a cfg predicate, outside a `not(…)`.
fn mentions_test(tokens: proc_macro2::TokenStream) -> bool {
    use proc_macro2::TokenTree;
    let mut tokens = tokens.into_iter().peekable();
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Ident(ident) if ident == "test" => return true,
            TokenTree::Ident(ident) if ident == "not" => {
                tokens.next();
            }
            TokenTree::Group(group) if mentions_test(group.stream()) => return true,
            _ => {}
        }
    }
    false
}

/// Fails with every violation that is not in the rule's baseline, and with
/// every unit of the baseline that no longer breaks the rule: the baseline
/// only shrinks.
pub fn assert_follows(rule: &str, violations: Vec<Violation>) {
    let file = format!("crates/factory-core/tests/conventions/baselines/{rule}.txt");
    let baseline = fs::read_to_string(workspace_root().join(&file)).unwrap_or_default();
    let problems = problems(&file, &baseline, &violations);
    assert!(problems.is_empty(), "{rule}:\n{}", problems.join("\n"));
}

/// The violations outside `baseline` (one `<path> <unit>` a line, `#` for a
/// comment), then the units of the baseline that no violation is in.
pub fn problems(file: &str, baseline: &str, violations: &[Violation]) -> Vec<String> {
    let baseline: BTreeSet<&str> = baseline
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let keys: BTreeSet<String> = violations.iter().map(Violation::key).collect();
    let mut problems: Vec<String> = violations
        .iter()
        .filter(|violation| !baseline.contains(violation.key().as_str()))
        .map(|violation| {
            format!(
                "{}:{} ({}): {}",
                violation.path, violation.line, violation.unit, violation.message
            )
        })
        .collect();
    for stale in baseline.into_iter().filter(|unit| !keys.contains(*unit)) {
        problems.push(format!(
            "{stale} follows the rule now: remove it from {file}"
        ));
    }
    problems
}

/// The line a piece of syntax starts on.
pub fn line(span: proc_macro2::Span) -> usize {
    span.start().line
}

/// Names the unit a visitor is in: the module path inside the file, the
/// type of the `impl`, the trait and the function.
#[derive(Default)]
pub struct Units {
    stack: Vec<String>,
}

impl Units {
    pub fn push(&mut self, name: String) {
        self.stack.push(name);
    }
    pub fn pop(&mut self) {
        self.stack.pop();
    }
    pub fn current(&self) -> String {
        if self.stack.is_empty() {
            "-".to_string()
        } else {
            self.stack.join("::")
        }
    }
}

/// The name of an `impl`'s type: `Foo` for `impl Foo`, `impl Trait for Foo<T>`.
pub fn impl_name(item: &syn::ItemImpl) -> String {
    match &*item.self_ty {
        syn::Type::Path(path) => path
            .path
            .segments
            .last()
            .map(|seg| seg.ident.to_string())
            .unwrap_or_default(),
        _ => "impl".to_string(),
    }
}

/// What a rule looks at in a file, each with where it is.
#[derive(Debug)]
pub enum Node {
    /// A path, in code or in a `use` (`serde_json::from_str`), by its segments.
    Path(Vec<String>),
    /// A macro call, by its path's segments (`anyhow::bail`).
    Macro(Vec<String>),
    /// A free function (not a method), with its signature's types:
    /// `(& str , Phase) -> Task`.
    Fn { name: String, signature: String },
    /// A trait declared.
    Trait(String),
}

pub struct Found {
    pub node: Node,
    pub unit: String,
    pub line: usize,
    /// Compiled only for tests: the file, or an item around it.
    pub test: bool,
}

/// Every path, macro call, function and trait of the file.
pub fn scan(file: &SourceFile) -> Vec<Found> {
    let mut scanner = Scanner {
        units: Units::default(),
        test: file.test,
        found: Vec::new(),
    };
    syn::visit::visit_file(&mut scanner, &file.ast);
    scanner.found
}

struct Scanner {
    units: Units,
    test: bool,
    found: Vec<Found>,
}

impl Scanner {
    fn add(&mut self, node: Node, line: usize) {
        self.found.push(Found {
            node,
            unit: self.units.current(),
            line,
            test: self.test,
        });
    }

    /// Visits an item inside `name`, as test code when its attributes say so.
    fn within(&mut self, name: Option<String>, attrs: &[Attribute], visit: impl FnOnce(&mut Self)) {
        let was_test = self.test;
        self.test |= is_test_only(attrs);
        if let Some(name) = &name {
            self.units.push(name.clone());
        }
        visit(self);
        if name.is_some() {
            self.units.pop();
        }
        self.test = was_test;
    }
}

fn signature(sig: &syn::Signature) -> String {
    use quote::ToTokens;
    let inputs: Vec<String> = sig
        .inputs
        .iter()
        .map(|input| match input {
            syn::FnArg::Receiver(receiver) => receiver.to_token_stream().to_string(),
            syn::FnArg::Typed(typed) => typed.ty.to_token_stream().to_string(),
        })
        .collect();
    format!("({}) {}", inputs.join(", "), sig.output.to_token_stream())
        .trim_end()
        .to_string()
}

fn segments(path: &syn::Path) -> Vec<String> {
    path.segments
        .iter()
        .map(|seg| seg.ident.to_string())
        .collect()
}

fn use_paths(tree: &syn::UseTree, prefix: &mut Vec<String>, out: &mut Vec<Vec<String>>) {
    match tree {
        syn::UseTree::Path(path) => {
            prefix.push(path.ident.to_string());
            use_paths(&path.tree, prefix, out);
            prefix.pop();
        }
        syn::UseTree::Name(name) => {
            out.push([prefix.clone(), vec![name.ident.to_string()]].concat())
        }
        syn::UseTree::Rename(rename) => {
            out.push([prefix.clone(), vec![rename.ident.to_string()]].concat())
        }
        syn::UseTree::Glob(_) => out.push([prefix.clone(), vec!["*".to_string()]].concat()),
        syn::UseTree::Group(group) => group
            .items
            .iter()
            .for_each(|item| use_paths(item, prefix, out)),
    }
}

impl<'ast> syn::visit::Visit<'ast> for Scanner {
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        self.within(Some(item.ident.to_string()), &item.attrs, |this| {
            syn::visit::visit_item_mod(this, item)
        });
    }
    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        self.within(Some(impl_name(item)), &item.attrs, |this| {
            syn::visit::visit_item_impl(this, item)
        });
    }
    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        self.within(None, &item.attrs, |this| {
            this.add(Node::Trait(item.ident.to_string()), line(item.ident.span()))
        });
        self.within(Some(item.ident.to_string()), &item.attrs, |this| {
            syn::visit::visit_item_trait(this, item)
        });
    }
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        let name = item.sig.ident.to_string();
        let node = Node::Fn {
            name: name.clone(),
            signature: signature(&item.sig),
        };
        self.within(None, &item.attrs, |this| {
            this.add(node, line(item.sig.ident.span()))
        });
        self.within(Some(name), &item.attrs, |this| {
            syn::visit::visit_item_fn(this, item)
        });
    }
    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.within(Some(item.sig.ident.to_string()), &item.attrs, |this| {
            syn::visit::visit_impl_item_fn(this, item)
        });
    }
    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        self.within(Some(item.sig.ident.to_string()), &item.attrs, |this| {
            syn::visit::visit_trait_item_fn(this, item)
        });
    }
    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        self.within(Some(item.ident.to_string()), &item.attrs, |this| {
            syn::visit::visit_item_const(this, item)
        });
    }
    fn visit_item_static(&mut self, item: &'ast syn::ItemStatic) {
        self.within(Some(item.ident.to_string()), &item.attrs, |this| {
            syn::visit::visit_item_static(this, item)
        });
    }
    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let mut paths = Vec::new();
        use_paths(&item.tree, &mut Vec::new(), &mut paths);
        self.within(None, &item.attrs, |this| {
            for path in paths {
                this.add(Node::Path(path), line(item.use_token.span));
            }
        });
    }
    fn visit_path(&mut self, path: &'ast syn::Path) {
        if let Some(first) = path.segments.first() {
            self.add(Node::Path(segments(path)), line(first.ident.span()));
        }
        syn::visit::visit_path(self, path);
    }
    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if let Some(first) = mac.path.segments.first() {
            self.add(Node::Macro(segments(&mac.path)), line(first.ident.span()));
        }
        // A macro's arguments are tokens: parse those that are expressions
        // (`format!`, `vec!`, `assert!`…) so the paths inside them count.
        if let Ok(args) = mac.parse_body_with(
            syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated,
        ) {
            for arg in &args {
                syn::visit::visit_expr(self, arg);
            }
        } else if let Ok(block) = mac.parse_body_with(syn::Block::parse_within) {
            for stmt in &block {
                syn::visit::visit_stmt(self, stmt);
            }
        }
    }
}
