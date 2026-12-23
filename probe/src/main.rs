//! Throwaway clone detector for shell, after scb-check's clones.py.
//!
//! probe sexp <file> | probe pairs <pairs.txt> | probe corpus <samples dir> <groups.json>
mod norm;
use norm::{VARIANTS, Variant, normalise};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use tree_sitter::{Node, Parser, Tree};

const NARROW: &[&str] = &["function_definition", "if_statement", "for_statement", "c_style_for_statement", "while_statement", "case_statement"];
const WIDE: &[&str] = &["subshell", "compound_statement", "pipeline"];
const SIZES: [&str; 3] = ["3-sloc", "2-statements", "2-statements-and-lists"];

fn is_candidate(v: Variant, n: Node) -> bool {
    if NARROW.contains(&n.kind()) { return n.is_named(); }
    // A function's own body would repeat the function's group.
    v.wide && n.is_named() && WIDE.contains(&n.kind()) && n.parent().is_none_or(|p| p.kind() != "function_definition")
}

fn kids<'t>(n: Node<'t>) -> Vec<Node<'t>> { let mut c = n.walk(); n.children(&mut c).collect() }

fn walk<'t>(root: Node<'t>, mut f: impl FnMut(Node<'t>)) {
    let mut stack = vec![root];
    while let Some(n) = stack.pop() { f(n); stack.extend(kids(n)); }
}

/// Lines holding a non-blank byte outside comments. Rows are 0-based.
fn sloc_rows(src: &[u8], root: Node) -> Vec<bool> {
    let mut code: Vec<bool> = src.iter().map(|b| !b.is_ascii_whitespace()).collect();
    walk(root, |n| if n.kind() == "comment" { code[n.byte_range()].fill(false) });
    let mut rows = vec![false; src.iter().filter(|b| **b == b'\n').count() + 1];
    let mut row = 0;
    for (i, b) in src.iter().enumerate() { if code[i] { rows[row] = true } if *b == b'\n' { row += 1 } }
    rows
}

fn span(n: Node) -> (usize, usize) {
    let (a, b) = (n.start_position(), n.end_position());
    (a.row, if b.column == 0 && b.row > a.row { b.row - 1 } else { b.row })
}

/// Statements linked by && or || count one each when `links` is set, and one together otherwise.
fn weight(n: Node, links: bool) -> usize {
    if links && n.kind() == "list" { kids(n).into_iter().filter(|c| c.is_named() && c.kind() != "comment").map(|c| weight(c, links)).sum() } else { 1 }
}

fn count(nodes: impl IntoIterator<Item = Node<'static>>, links: bool) -> usize {
    nodes.into_iter().filter(|c| c.is_named() && c.kind() != "comment").map(|c| weight(c, links)).sum()
}

/// scb-check a861822 takes the largest number of direct statements in any body of the node.
fn body_statements(n: Node, links: bool) -> usize {
    // SAFETY: throwaway lifetime shortcut, every node lives as long as its tree in the caller.
    let n: Node<'static> = unsafe { std::mem::transmute(n) };
    match n.kind() {
        "if_statement" => {
            let all = kids(n);
            let then = all.iter().position(|c| c.kind() == "then").unwrap_or(0);
            let own = count(all[then + 1..].iter().copied().filter(|c| !matches!(c.kind(), "elif_clause" | "else_clause")), links);
            all.into_iter().filter(|c| matches!(c.kind(), "elif_clause" | "else_clause")).map(|c| {
                let k = kids(c);
                let from = k.iter().position(|c| matches!(c.kind(), "then" | "else")).unwrap_or(0);
                count(k[from + 1..].iter().copied(), links)
            }).max().unwrap_or(0).max(own)
        }
        // Python's match body holds its cases.
        "case_statement" => kids(n).iter().filter(|c| c.kind() == "case_item").count(),
        // A pipeline has no body.
        "pipeline" => 0,
        "subshell" | "compound_statement" => count(kids(n), links),
        _ => n.child_by_field_name("body").map_or(0, |b| match b.kind() {
            "do_group" | "compound_statement" | "subshell" => count(kids(b), links),
            _ => 1,
        }),
    }
}

fn passes(n: Node, sloc: &[bool]) -> [bool; 3] {
    let (a, b) = span(n);
    [sloc[a..=b].iter().filter(|s| **s).count() >= 3, body_statements(n, false) >= 2, body_statements(n, true) >= 2]
}

struct File { path: String, src: Vec<u8>, tree: Tree, sloc: Vec<bool> }

#[derive(Serialize, Clone)]
struct Member { file: String, start: usize, end: usize, kind: String, passes: [bool; 3] }

#[derive(Serialize)]
struct Group { variant: &'static str, sample: String, form: String, members: Vec<Member> }

#[derive(Serialize)]
struct Row { sample: String, variant: &'static str, size: &'static str, sloc: usize, clone_lines: usize, ratio: f64, groups: usize, instances: usize }

#[derive(Serialize)]
struct Sample { sample: String, files: usize, excluded: Vec<String>, sloc: usize, sloc_all_files: usize,
    /// SLOC inside a block that the narrow or wide node types compare, whatever its size.
    sloc_in_narrow: usize, sloc_in_wide: usize,
    /// SLOC inside multi-line single or double quoted strings.
    sloc_in_long_strings: usize }

fn parse(p: &mut Parser, src: &[u8]) -> Tree { p.parse(src, None).unwrap() }

fn corpus(dir: &str, groups_out: &str) {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_bash::LANGUAGE.into()).unwrap();
    let (mut rows, mut samples, mut dump) = (vec![], vec![], vec![]);
    for name in ["git-t", "gnu-build-aux", "gnu-configure", "bash-completion", "oh-my-bash"] {
        let list = std::fs::read_to_string(format!("{dir}/lists/{name}.txt")).unwrap();
        let (mut files, mut excluded, mut all) = (vec![], vec![], 0);
        for path in list.lines() {
            let src = std::fs::read(format!("{dir}/{path}")).unwrap();
            let tree = parse(&mut parser, &src);
            let sloc = sloc_rows(&src, tree.root_node());
            all += sloc.iter().filter(|s| **s).count();
            if tree.root_node().has_error() { excluded.push(path.to_string()); continue; }
            files.push(File { path: path.to_string(), src, tree, sloc });
        }
        let total: usize = files.iter().map(|f| f.sloc.iter().filter(|s| **s).count()).sum();
        let inside = |test: &dyn Fn(Node) -> bool| files.iter().map(|f| {
            let mut hit = vec![false; f.sloc.len()];
            walk(f.tree.root_node(), |n| if test(n) { let (a, b) = span(n); hit[a..=b].fill(true) });
            hit.iter().zip(&f.sloc).filter(|(h, s)| **h && **s).count()
        }).sum::<usize>();
        samples.push(Sample { sample: name.into(), files: list.lines().count(), sloc: total, sloc_all_files: all,
            sloc_in_narrow: inside(&|n| is_candidate(VARIANTS[0], n)), sloc_in_wide: inside(&|n| is_candidate(VARIANTS[7], n)),
            sloc_in_long_strings: inside(&|n| matches!(n.kind(), "raw_string" | "string") && { let (a, b) = span(n); b > a }),
            excluded });
        for v in VARIANTS {
            let mut groups: BTreeMap<String, Vec<(usize, Member)>> = BTreeMap::new();
            for (i, f) in files.iter().enumerate() {
                walk(f.tree.root_node(), |n| if is_candidate(v, n) {
                    let p = passes(n, &f.sloc);
                    if !p.contains(&true) { return; }
                    let (a, b) = span(n);
                    groups.entry(normalise(v, &f.src, n)).or_default().push((i, Member { file: f.path.clone(), start: a + 1, end: b + 1, kind: n.kind().into(), passes: p }));
                });
            }
            for (s, size) in SIZES.iter().enumerate() {
                let mut lines: HashSet<(usize, usize)> = HashSet::new();
                let (mut n_groups, mut instances) = (0, 0);
                for members in groups.values() {
                    let m: Vec<_> = members.iter().filter(|m| m.1.passes[s]).collect();
                    if m.len() < 2 { continue; }
                    n_groups += 1; instances += m.len();
                    for (i, m) in m { lines.extend((m.start - 1..m.end).filter(|r| files[*i].sloc[*r]).map(|r| (*i, r))); }
                }
                rows.push(Row { sample: name.into(), variant: v.id, size, sloc: total, clone_lines: lines.len(),
                    ratio: if total == 0 { f64::NAN } else { lines.len() as f64 / total as f64 }, groups: n_groups, instances });
            }
            for (form, members) in groups {
                let ok = (0..2).any(|s| members.iter().filter(|m| m.1.passes[s]).count() >= 2);
                if ok { dump.push(Group { variant: v.id, sample: name.into(), form, members: members.into_iter().map(|m| m.1).collect() }); }
            }
        }
    }
    std::fs::write(groups_out, serde_json::to_string(&dump).unwrap()).unwrap();
    println!("{}", serde_json::to_string_pretty(&serde_json::json!({ "samples": samples, "rows": rows })).unwrap());
}

#[derive(Serialize)]
struct PairResult { id: String, class: String, label: String, change: String, passes: [bool; 3], matched: BTreeMap<&'static str, bool> }

fn pairs(path: &str) {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_bash::LANGUAGE.into()).unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    let mut out = vec![];
    for block in text.split("\n=== ").skip(1) {
        let (head, body) = block.split_once('\n').unwrap();
        let h: Vec<&str> = head.split(" | ").collect();
        let (a, b) = body.split_once("\n---\n").unwrap();
        let sides: Vec<(String, Tree)> = [a, b].iter().map(|s| { let s = format!("{}\n", s.trim_end()); let t = parse(&mut parser, s.as_bytes()); (s, t) }).collect();
        let mut size = [true; 3];
        let mut matched = BTreeMap::new();
        for v in VARIANTS {
            let forms: Vec<Option<String>> = sides.iter().map(|(s, t)| {
                assert!(!t.root_node().has_error(), "{} has a parse error", h[0]);
                let mut top = t.root_node().named_child(0).unwrap();
                // A redirect wraps the block it applies to.
                while !is_candidate(VARIANTS[7], top) { top = top.named_child(0).expect(h[0]); }
                let p = passes(top, &sloc_rows(s.as_bytes(), t.root_node()));
                for i in 0..3 { size[i] &= p[i]; }
                is_candidate(v, top).then(|| normalise(v, s.as_bytes(), top))
            }).collect();
            if std::env::var("SHOW").as_deref() == Ok(h[0]) { eprintln!("{} {}\n  {:?}\n  {:?}", h[0], v.id, forms[0], forms[1]); }
            matched.insert(v.id, forms[0].is_some() && forms[0] == forms[1]);
        }
        out.push(PairResult { id: h[0].into(), class: h[1].into(), label: h[2].into(), change: h[3].into(), passes: size, matched });
    }
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}

fn run() {
    let args: Vec<String> = std::env::args().collect();
    match args[1].as_str() {
        "sexp" => {
            let mut p = Parser::new();
            p.set_language(&tree_sitter_bash::LANGUAGE.into()).unwrap();
            let src = std::fs::read(&args[2]).unwrap();
            let t = parse(&mut p, &src);
            println!("{}", t.root_node().to_sexp());
            for v in VARIANTS { println!("{}\t{}", v.id, normalise(v, &src, t.root_node())); }
        }
        "pairs" => pairs(&args[2]),
        "corpus" => corpus(&args[2], &args[3]),
        other => panic!("unknown command {other}"),
    }
}

fn main() {
    // Long && chains nest one level per link.
    std::thread::Builder::new().stack_size(1 << 30).spawn(run).unwrap().join().unwrap();
}
