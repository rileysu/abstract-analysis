//! References that do not use the text rule. `rename` finds each macro with
//! `syn`, and `measure` reads the measures with `syn` and rustc's lexer, so it
//! uses no tree-sitter at all.

use std::ops::Range;

use proc_macro2::Span;
use ra_ap_rustc_lexer::{FrontmatterAllowed, TokenKind, strip_shebang, tokenize};
use syn::{spanned::Spanned, visit::{self, Visit}};

use crate::measures::{Decisions, Function, Lines, Measures};

const PRIMITIVES: [&str; 17] = [
    "u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64", "u128", "i128", "isize", "usize", "f32", "f64", "bool", "str", "char",
];

pub struct Reference {
    /// Where each macro named after a primitive type has its name.
    pub names: Vec<Range<usize>>,
    /// The source with each of those names replaced by as many `q`s.
    pub renamed: String,
    pub measures: Measures,
}

/// Nothing when `syn` rejects the file.
pub fn reference(source: &str) -> Option<Reference> {
    let start = if source.starts_with('\u{feff}') { 3 } else { 0 };
    let start = start + strip_shebang(&source[start..]).unwrap_or(0);
    let file = syn::parse_str::<syn::File>(&source[start..]).ok()?;
    let mut found = Found { names: Vec::new(), open: vec![Decisions::default()], functions: Vec::new() };
    found.visit_file(&file);
    let names: Vec<_> = found.names.iter().map(|name| name.start + start..name.end + start).collect();
    let mut renamed = source.to_owned();
    for name in &names {
        renamed.replace_range(name.clone(), &"q".repeat(name.len()));
    }
    let lines = lines(source, start);
    let mut functions = found.functions;
    for function in &mut functions {
        function.sloc = lines.sloc.range(function.first_line..=function.last_line).count();
    }
    functions.sort_by_key(|f| (f.first_line, f.last_line));
    proc_macro2::extra::invalidate_current_thread_spans();
    Some(Reference { names, renamed, measures: Measures { functions, lines } })
}

fn lines(source: &str, start: usize) -> Lines {
    let mut lines = Lines::default();
    if start > 3 {
        lines.sloc.insert(0);
    }
    let (mut at, mut row) = (start, 0);
    for token in tokenize(&source[start..], FrontmatterAllowed::No) {
        let end = at + token.len as usize;
        let last = row + source[at..end].matches('\n').count();
        match token.kind {
            TokenKind::Whitespace => {}
            TokenKind::LineComment { .. } | TokenKind::BlockComment { .. } => lines.comment.extend(row..=last),
            _ => lines.sloc.extend(row..=last),
        }
        (at, row) = (end, last);
    }
    lines
}

struct Found {
    names: Vec<Range<usize>>,
    /// Decisions of each function being read, innermost last. The first entry
    /// takes code outside any function.
    open: Vec<Decisions>,
    functions: Vec<Function>,
}

impl Found {
    fn function(&mut self, start: Span, end: Span, visit: impl FnOnce(&mut Self)) {
        self.open.push(Decisions::default());
        visit(self);
        let decisions = self.open.pop().expect("pushed above");
        self.functions.push(Function {
            first_line: start.start().line - 1,
            last_line: end.end().line - 1,
            sloc: 0,
            cc: decisions.cc(),
            lookup: decisions.lookup(),
            cognitive: 0,
        });
    }
    fn decisions(&mut self) -> &mut Decisions {
        self.open.last_mut().expect("the first entry is never popped")
    }
}

fn start(vis: &syn::Visibility, sig: &syn::Signature) -> Span {
    if matches!(vis, syn::Visibility::Inherited) { sig.span() } else { vis.span() }
}

impl<'ast> Visit<'ast> for Found {
    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if let Some(name) = node.path.get_ident()
            && PRIMITIVES.iter().any(|primitive| name == primitive)
        {
            self.names.push(name.span().byte_range());
        }
    }
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.function(start(&node.vis, &node.sig), node.block.span(), |found| visit::visit_item_fn(found, node));
    }
    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.function(start(&node.vis, &node.sig), node.block.span(), |found| visit::visit_impl_item_fn(found, node));
    }
    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        if let Some(block) = &node.default {
            self.function(node.sig.span(), block.span(), |found| visit::visit_trait_item_fn(found, node));
        }
    }
    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        self.decisions().other += 1;
        visit::visit_expr_if(self, node);
    }
    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.decisions().other += 1;
        visit::visit_expr_for_loop(self, node);
    }
    fn visit_expr_while(&mut self, node: &'ast syn::ExprWhile) {
        self.decisions().other += 1;
        visit::visit_expr_while(self, node);
    }
    fn visit_expr_loop(&mut self, node: &'ast syn::ExprLoop) {
        self.decisions().other += 1;
        visit::visit_expr_loop(self, node);
    }
    fn visit_expr_match(&mut self, node: &'ast syn::ExprMatch) {
        self.decisions().add_match(node.arms.len());
        visit::visit_expr_match(self, node);
    }
    fn visit_pat_guard(&mut self, node: &'ast syn::PatGuard) {
        self.decisions().other += 1;
        visit::visit_pat_guard(self, node);
    }
    fn visit_local_init(&mut self, node: &'ast syn::LocalInit) {
        self.decisions().other += usize::from(node.diverge.is_some());
        visit::visit_local_init(self, node);
    }
    fn visit_bin_op(&mut self, node: &'ast syn::BinOp) {
        self.decisions().other += usize::from(matches!(node, syn::BinOp::And(_) | syn::BinOp::Or(_)));
    }
}
