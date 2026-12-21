//! Throwaway probe: parse a list of files with one grammar and report
//! error-node coverage and parse throughput as JSON.
//!
//! Usage: probe <lang> <file-list> [--detail]
//!        probe --abi
use std::{env, fs, time::Instant};
use tree_sitter::{Language, Node, Parser};

fn language(name: &str) -> Language {
    match name {
        "rust" => tree_sitter_rust::LANGUAGE.into(),
        "python" => tree_sitter_python::LANGUAGE.into(),
        "javascript" => tree_sitter_javascript::LANGUAGE.into(),
        "typescript" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        "bash" => tree_sitter_bash::LANGUAGE.into(),
        other => panic!("unknown language {other}"),
    }
}

#[derive(serde::Serialize, Default)]
struct Issue {
    kind: &'static str,
    line: usize,
    bytes: usize,
    text: String,
}

#[derive(serde::Serialize, Default)]
struct FileReport {
    path: String,
    bytes: usize,
    error_bytes: usize,
    error_nodes: usize,
    missing_nodes: usize,
    issues: Vec<Issue>,
}

#[derive(serde::Serialize)]
struct Summary {
    lang: String,
    tree_sitter_abi: usize,
    files: usize,
    files_with_issue: usize,
    bytes: usize,
    error_bytes: usize,
    error_nodes: usize,
    missing_nodes: usize,
    best_parse_secs: f64,
    ms_per_mb: f64,
    failed_files: Vec<FileReport>,
}

fn collect(node: Node, src: &[u8], rep: &mut FileReport) {
    if node.is_error() {
        rep.error_nodes += 1;
        rep.error_bytes += node.end_byte() - node.start_byte();
        let text = String::from_utf8_lossy(&src[node.start_byte()..node.end_byte()]);
        rep.issues.push(Issue {
            kind: "ERROR",
            line: node.start_position().row + 1,
            bytes: node.end_byte() - node.start_byte(),
            text: text.chars().take(120).collect(),
        });
        return; // nested errors are inside this byte range already
    }
    if node.is_missing() {
        rep.missing_nodes += 1;
        rep.issues.push(Issue {
            kind: "MISSING",
            line: node.start_position().row + 1,
            bytes: 0,
            text: node.kind().to_string(),
        });
        return;
    }
    if !node.has_error() {
        return;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect(child, src, rep);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args[1] == "--abi" {
        for l in ["rust", "python", "javascript", "typescript", "tsx", "bash"] {
            let lang = language(l);
            let mut p = Parser::new();
            let ok = p.set_language(&lang).is_ok();
            println!("{l}\tabi={}\tloads={ok}", lang.abi_version());
        }
        println!("tree-sitter LANGUAGE_VERSION={} MIN_COMPATIBLE={}",
            tree_sitter::LANGUAGE_VERSION, tree_sitter::MIN_COMPATIBLE_LANGUAGE_VERSION);
        return;
    }
    if args[1] == "--sexp" {
        let lang = language(&args[2]);
        let mut parser = Parser::new();
        parser.set_language(&lang).unwrap();
        let tree = parser.parse(fs::read(&args[3]).unwrap(), None).unwrap();
        println!("{}", tree.root_node().to_sexp());
        return;
    }
    if args[1] == "--deep" {
        // Debug: print every ERROR/MISSING node, nested ones included.
        let lang = language(&args[2]);
        let mut parser = Parser::new();
        parser.set_language(&lang).unwrap();
        let src = fs::read(&args[3]).unwrap();
        let tree = parser.parse(&src, None).unwrap();
        let root = tree.root_node();
        if root.is_error() {
            // Orphan tokens directly under a root ERROR show where recovery broke.
            let mut c = root.walk();
            for ch in root.children(&mut c).filter(|ch| !ch.is_named()).take(10) {
                println!("orphan {:?} at L{}", ch.kind(), ch.start_position().row + 1);
            }
        }
        if let Ok(line) = env::var("NEAR") {
            let line: usize = line.parse().unwrap();
            let mut c = root.walk();
            for ch in root.children(&mut c) {
                let (a, b) = (ch.start_position().row + 1, ch.end_position().row + 1);
                if b + 40 >= line && a <= line + 2 {
                    println!("child {} L{a}-L{b} {:?}", ch.kind(), String::from_utf8_lossy(&src[ch.start_byte()..ch.end_byte().min(ch.start_byte() + 60)]));
                }
            }
        }
        // Largest named descendants: a runaway here-document or string shows up here.
        let mut all = vec![root];
        let mut big = Vec::new();
        while let Some(n) = all.pop() {
            let size = n.end_byte() - n.start_byte();
            if n.id() != root.id() && size * 20 > src.len() && n.is_named() && !n.is_error() {
                big.push((size, n.kind(), n.start_position().row + 1, n.end_position().row + 1));
            }
            if size * 20 > src.len() {
                let mut c = n.walk();
                all.extend(n.children(&mut c));
            }
        }
        big.sort_by(|a, b| b.0.cmp(&a.0));
        for (size, kind, a, b) in big.iter().take(5) {
            println!("big {kind} L{a}-L{b} {size}B");
        }
        let mut stack = vec![root];
        let mut n = 0;
        while let Some(node) = stack.pop() {
            if (node.is_error() || node.is_missing()) && n < 40 {
                n += 1;
                let t = String::from_utf8_lossy(&src[node.start_byte()..node.end_byte().min(node.start_byte() + 80)]);
                println!("{} L{}-L{} {}B {:?}", if node.is_missing() { "MISSING" } else { "ERROR" },
                    node.start_position().row + 1, node.end_position().row + 1, node.end_byte() - node.start_byte(), t);
            }
            if node.has_error() {
                let mut c = node.walk();
                let kids: Vec<_> = node.children(&mut c).collect();
                stack.extend(kids.into_iter().rev());
            }
        }
        return;
    }
    let lang_name = &args[1];
    let detail = args.iter().any(|a| a == "--detail");
    let lang = language(lang_name);
    let mut parser = Parser::new();
    parser.set_language(&lang).expect("grammar loads");

    let paths: Vec<String> = fs::read_to_string(&args[2])
        .unwrap()
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    let sources: Vec<(String, Vec<u8>)> = paths
        .into_iter()
        .map(|p| {
            let b = fs::read(&p).unwrap();
            (p, b)
        })
        .collect();

    // Throughput: best of 5 full passes, parse only (files already in memory).
    let mut best = f64::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        for (_, src) in &sources {
            let tree = parser.parse(src, None).unwrap();
            std::hint::black_box(&tree);
        }
        best = best.min(t.elapsed().as_secs_f64());
    }

    let mut reports = Vec::new();
    for (path, src) in &sources {
        let tree = parser.parse(src, None).unwrap();
        let mut rep = FileReport { path: path.clone(), bytes: src.len(), ..Default::default() };
        collect(tree.root_node(), src, &mut rep);
        reports.push(rep);
    }
    let bytes: usize = reports.iter().map(|r| r.bytes).sum();
    let mut failed: Vec<FileReport> = reports
        .iter()
        .filter(|r| r.error_nodes + r.missing_nodes > 0)
        .map(|r| FileReport {
            path: r.path.clone(),
            bytes: r.bytes,
            error_bytes: r.error_bytes,
            error_nodes: r.error_nodes,
            missing_nodes: r.missing_nodes,
            issues: if detail { r.issues.iter().take(20).map(|i| Issue { kind: i.kind, line: i.line, bytes: i.bytes, text: i.text.clone() }).collect() } else { vec![] },
        })
        .collect();
    failed.sort_by(|a, b| b.error_bytes.cmp(&a.error_bytes));
    let summary = Summary {
        lang: lang_name.clone(),
        tree_sitter_abi: lang.abi_version(),
        files: reports.len(),
        files_with_issue: failed.len(),
        bytes,
        error_bytes: reports.iter().map(|r| r.error_bytes).sum(),
        error_nodes: reports.iter().map(|r| r.error_nodes).sum(),
        missing_nodes: reports.iter().map(|r| r.missing_nodes).sum(),
        best_parse_secs: best,
        ms_per_mb: best * 1000.0 / (bytes as f64 / 1_048_576.0),
        failed_files: failed,
    };
    println!("{}", serde_json::to_string_pretty(&summary).unwrap());
}
