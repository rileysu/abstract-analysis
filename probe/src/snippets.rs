//! Cases the 7 repos may not hold.

use std::fmt::Write;

use crate::{flat, methods::{Method, Parsers}, reference::reference};

const PRIMITIVES: [&str; 17] = [
    "u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64", "u128", "i128", "isize", "usize", "f32", "f64", "bool", "str", "char",
];

/// `CALL` stands for the macro call.
const POSITIONS: [(&str, &str); 6] = [
    ("expression", "fn f() { let a = CALL; g(1, CALL); }"),
    ("statement", "fn f() { CALL; if a && b { CALL } }"),
    ("item", "CALL; fn f() {}"),
    ("pattern", "fn f() { match a { CALL => 1, _ => 2 }; }"),
    ("type", "fn f(a: CALL) {}"),
    ("impl member", "impl A { CALL; fn f() {} }"),
];

const EDGES: [(&str, &str); 10] = [
    ("call in a string", r#"fn f() { let a = "str![x]"; let b = str!["str![x]"]; }"#),
    ("call in a raw string", r##"fn f() { let b = str![[r#" str![x] // "#]]; }"##),
    ("call in a comment", "fn f() { /* str![x] */ str![x]; } // str!(x)\n/// str![x]\nfn g() {}"),
    ("call in a macro argument", "fn f() { h!(str![x], u8!(1)); str![str![x]]; }"),
    ("longer identifier", "fn f() { my_str![x]; strx![x]; str![x]; }"),
    ("path", "fn f() { snapbox::str![x]; str![x]; }"),
    ("not equal", "fn f() { let a = b as u8 != (c); str![x]; }"),
    ("raw identifier", "fn f() { r#str![x]; str![x]; }"),
    ("line break", "fn f() { str\n  !\n  [x]; }"),
    ("comment before the bang", "fn f() { str /* c */ ![x]; }"),
];

pub fn report(parsers: &mut Parsers) -> String {
    let mut out = String::from(
        "\n## Snippets\n\nA snippet passes when its tree equals the tree of the snippet renamed by `syn`, with no error.\n\n| Case | Snippets |",
    );
    let labels: Vec<_> = Method::ALL.iter().map(|method| method.label()).collect();
    writeln!(out, " {} |\n| --- | ---: |{}", labels.join(" | "), " ---: |".repeat(labels.len())).unwrap();
    for (name, template) in POSITIONS {
        let snippets: Vec<_> = PRIMITIVES
            .iter()
            .flat_map(|primitive| ["(1)", "[1]", "{1}"].map(|arguments| template.replace("CALL", &format!("{primitive}!{arguments}"))))
            .collect();
        row(&mut out, parsers, &format!("17 names, 3 delimiters, {name}"), &snippets);
    }
    for (name, snippet) in EDGES {
        row(&mut out, parsers, name, &[snippet.to_owned()]);
    }
    out
}

fn row(out: &mut String, parsers: &mut Parsers, name: &str, snippets: &[String]) {
    // `syn` rejects `{1};` in some positions, and those snippets are left out.
    let usable: Vec<_> = snippets
        .iter()
        .filter_map(|snippet| {
            let tree = parsers.official(&reference(snippet)?.renamed);
            (!tree.root_node().has_error()).then_some((snippet, tree))
        })
        .collect();
    write!(out, "| {name} | {} |", usable.len()).unwrap();
    for method in Method::ALL {
        let passed = usable.iter().filter(|(snippet, expected)| flat(&parsers.parse(method, snippet).tree) == flat(expected)).count();
        write!(out, " {passed} |").unwrap();
    }
    out.push('\n');
}
