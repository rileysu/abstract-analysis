//! Normalises a tree-sitter-bash subtree to a string. Equal strings are clones.
use std::collections::{HashMap, HashSet};
use tree_sitter::Node;

#[derive(Clone, Copy, PartialEq)]
pub enum Command { Rename, Keep }

/// What happens to unquoted words that are not command names.
#[derive(Clone, Copy, PartialEq)]
pub enum Words { Placeholder, KeepOptions, KeepAll }

/// How quoted strings, numbers and heredoc bodies are treated.
#[derive(Clone, Copy, PartialEq)]
pub enum Data {
    /// $STR for a whole string, expansions included, and $INT for a number, as scb-check does.
    Typed,
    /// Literal text becomes $LIT, and expansions inside strings and heredocs stay.
    Open,
    /// Text is kept.
    Text,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Subcommand { No, AnyFirstWord, Listed }

#[derive(Clone, Copy)]
pub struct Variant {
    pub id: &'static str,
    pub command: Command,
    pub words: Words,
    pub data: Data,
    pub subcommand: Subcommand,
    /// Ignore quoting, ${x} against $x, backticks, the function keyword and [[ against [.
    pub fold: bool,
    /// Also compare subshells, brace groups and pipelines.
    pub wide: bool,
}

const BASE: Variant = Variant { id: "", command: Command::Keep, words: Words::KeepOptions, data: Data::Open, subcommand: Subcommand::No, fold: false, wide: false };

pub const VARIANTS: [Variant; 8] = [
    Variant { id: "V1-port", command: Command::Rename, words: Words::Placeholder, data: Data::Typed, ..BASE },
    Variant { id: "V2-commands", words: Words::Placeholder, data: Data::Typed, ..BASE },
    Variant { id: "V3-options", ..BASE },
    Variant { id: "V4-first-word", subcommand: Subcommand::AnyFirstWord, fold: true, ..BASE },
    Variant { id: "V5-subcommand-list", subcommand: Subcommand::Listed, fold: true, ..BASE },
    Variant { id: "V6-words", words: Words::KeepAll, ..BASE },
    Variant { id: "V7-variables-only", words: Words::KeepAll, data: Data::Text, ..BASE },
    Variant { id: "V8-list-wide", subcommand: Subcommand::Listed, fold: true, wide: true, ..BASE },
];

/// Commands whose first plain word picks what runs.
const MULTI: &[&str] = &[
    "git", "hg", "svn", "gh", "docker", "podman", "kubectl", "helm", "npm", "yarn", "pnpm", "pip", "pip3",
    "cargo", "rustup", "go", "brew", "apt", "apt-get", "dnf", "yum", "zypper", "pacman", "snap", "systemctl",
    "launchctl", "aws", "gcloud", "az", "terraform", "vagrant", "ip", "tmux", "conda", "openssl",
    // Commands that run the command named by their first plain word.
    "sudo", "doas", "env", "exec", "command", "builtin", "nohup", "nice", "xargs", "time", "eval",
];

/// Options of listed commands that take the next word as their value.
fn takes_value(command: &str, option: &str) -> bool {
    matches!((command, option), ("git", "-C" | "-c") | ("sudo" | "doas", "-u" | "-g") | ("nice", "-n") | ("xargs", "-n" | "-P" | "-I" | "-L" | "-d"))
}

enum Part { Lit(String), Code(String) }

pub struct Normaliser<'a> {
    v: Variant,
    src: &'a [u8],
    names: HashMap<String, usize>,
    variables: HashSet<String>,
    functions: HashSet<String>,
}

fn children<'t>(n: Node<'t>) -> Vec<Node<'t>> {
    let mut c = n.walk();
    n.children(&mut c).filter(|c| c.kind() != "comment").collect()
}

pub fn normalise(v: Variant, src: &[u8], root: Node) -> String {
    let mut n = Normaliser { v, src, names: HashMap::new(), variables: HashSet::new(), functions: HashSet::new() };
    n.collect_names(root);
    n.node(root)
}

impl<'a> Normaliser<'a> {
    fn text(&self, n: Node) -> String { String::from_utf8_lossy(&self.src[n.byte_range()]).into_owned() }

    fn collect_names(&mut self, root: Node) {
        let mut stack = vec![root];
        while let Some(n) = stack.pop() {
            if n.kind() == "variable_name" { self.variables.insert(self.text(n)); }
            if n.kind() == "function_definition" && let Some(name) = n.child_by_field_name("name") {
                self.functions.insert(self.text(name));
            }
            stack.extend(children(n));
        }
    }

    fn rename(&mut self, name: String) -> String {
        let next = self.names.len() + 1;
        format!("$V{}", self.names.entry(name).or_insert(next))
    }

    fn typed(&self) -> bool { self.v.data == Data::Typed }

    fn node(&mut self, n: Node) -> String {
        match n.kind() {
            "variable_name" => { let t = self.text(n); self.rename(t) }
            "special_variable_name" | "test_operator" | "file_descriptor" => format!("{}:{}", n.kind(), self.text(n)),
            "heredoc_start" | "heredoc_end" => String::new(),
            "heredoc_body" => self.heredoc(n),
            "function_definition" => self.function(n),
            "command" | "declaration_command" | "unset_command" => self.command(n),
            // The 2 of >&2 is part of the redirect operator, not data.
            "number" if n.prev_sibling().is_some_and(|p| matches!(p.kind(), ">&" | "<&")) => format!("fd:{}", self.text(n)),
            "word" | "number" | "string" | "raw_string" | "ansi_c_string" | "translated_string" | "concatenation"
            | "regex" | "extglob_pattern" | "simple_expansion" | "expansion" => self.wordlike(n),
            _ => self.generic(n),
        }
    }

    fn generic(&mut self, n: Node) -> String {
        let kids = children(n);
        if kids.is_empty() {
            let t = self.text(n);
            // Line layout is not syntax.
            if matches!(t.trim(), "" | ";") { return String::new(); }
            if n.is_named() { return n.kind().to_string(); }
            if self.v.fold {
                match t.as_str() {
                    "[[" => return "[".into(),
                    "]]" => return "]".into(),
                    "`" => return if n.next_sibling().is_some() { "$(".into() } else { ")".into() },
                    _ => {}
                }
            }
            return t;
        }
        let parts: Vec<String> = kids.into_iter().map(|c| self.node(c)).filter(|s| !s.is_empty()).collect();
        format!("{}({})", n.kind(), parts.join(","))
    }

    fn function(&mut self, n: Node) -> String {
        let parts: Vec<String> = children(n).into_iter().filter_map(|c| {
            if Some(c) == n.child_by_field_name("name") { let t = self.text(c); return Some(self.rename(t)); }
            if self.v.fold && matches!(c.kind(), "function" | "(" | ")") { return None; }
            Some(self.node(c)).filter(|s| !s.is_empty())
        }).collect();
        format!("function({})", parts.join(","))
    }

    fn heredoc(&mut self, n: Node) -> String {
        if self.typed() { return "$STR".into(); }
        // The grammar gives text between expansions no node when nothing splits it, so gaps count as text.
        let parts = self.with_gaps(n);
        format!("heredoc({})", self.join(parts))
    }

    /// The children of `n` that are code, with the source text between them as literals.
    fn with_gaps(&mut self, n: Node) -> Vec<Part> {
        let mut parts = Vec::new();
        let mut at = n.start_byte();
        for c in children(n) {
            if matches!(c.kind(), "string_content" | "heredoc_content" | "\"" | "$\"" | "$") { continue; }
            parts.push(Part::Lit(String::from_utf8_lossy(&self.src[at..c.start_byte()]).into_owned()));
            parts.push(Part::Code(self.node(c)));
            at = c.end_byte();
        }
        parts.push(Part::Lit(String::from_utf8_lossy(&self.src[at..n.end_byte()]).into_owned()));
        parts
    }

    /// Joins parts, merging neighbouring literals and dropping quotes and empty literals.
    fn join(&self, parts: Vec<Part>) -> String {
        let mut out: Vec<String> = Vec::new();
        let mut lit = String::new();
        let flush = |lit: &mut String, out: &mut Vec<String>| {
            if !lit.trim_matches('"').is_empty() {
                out.push(if self.v.data == Data::Text { format!("{lit:?}") } else { "$LIT".into() });
            }
            lit.clear();
        };
        for p in parts {
            match p {
                Part::Lit(t) => lit.push_str(&t),
                Part::Code(c) => { flush(&mut lit, &mut out); out.push(c); }
            }
        }
        flush(&mut lit, &mut out);
        out.join("+")
    }

    fn word(&mut self, text: String) -> Part {
        if self.typed() { return Part::Code("$STR".into()); }
        if self.v.words == Words::KeepAll {
            if self.variables.contains(&text) { return Part::Code(self.rename(text)); }
            return Part::Code(format!("w:{text}"));
        }
        Part::Lit(text)
    }

    fn parts(&mut self, n: Node) -> Vec<Part> {
        match n.kind() {
            "word" | "regex" | "extglob_pattern" => vec![self.word(self.text(n))],
            "number" => vec![if self.typed() { Part::Code("$INT".into()) } else { Part::Lit(self.text(n)) }],
            "raw_string" | "ansi_c_string" => vec![if self.typed() { Part::Code("$STR".into()) } else { Part::Lit(self.text(n)) }],
            "translated_string" | "string" if self.typed() => vec![Part::Code("$STR".into())],
            "translated_string" => children(n).into_iter().filter(|c| c.is_named()).flat_map(|c| self.parts(c)).collect(),
            "string" => self.with_gaps(n),
            "concatenation" => children(n).into_iter().flat_map(|c| self.parts(c)).collect(),
            "expansion" if self.v.fold => {
                let kids = children(n);
                // ${x} is $x.
                if kids.len() == 3 && matches!(kids[1].kind(), "variable_name" | "special_variable_name") {
                    let name = self.node(kids[1]);
                    vec![Part::Code(format!("simple_expansion($,{name})"))]
                } else { vec![Part::Code(self.generic(n))] }
            }
            "simple_expansion" | "expansion" => vec![Part::Code(self.generic(n))],
            _ => vec![Part::Code(self.node(n))],
        }
    }

    fn wordlike(&mut self, n: Node) -> String {
        let quoted = matches!(n.kind(), "string" | "translated_string");
        let parts = self.parts(n);
        let has_code = parts.iter().any(|p| matches!(p, Part::Code(_)));
        let body = self.join(parts);
        let body = if body.is_empty() { "$LIT".to_string() } else { body };
        if quoted && has_code && !self.v.fold && !self.typed() { format!("string({body})") } else { body }
    }

    fn command(&mut self, n: Node) -> String {
        let mut out = Vec::new();
        let mut name = String::new();
        let mut want_sub = false;
        let mut skip_value = false;
        for c in children(n) {
            if c.kind() == "command_name" {
                let inner = c.child(0).unwrap_or(c);
                name = self.text(c);
                want_sub = match self.v.subcommand {
                    Subcommand::No => false,
                    Subcommand::AnyFirstWord => true,
                    Subcommand::Listed => MULTI.contains(&name.as_str()),
                };
                out.push(if inner.kind() != "word" { self.node(inner) }
                    else if self.v.command == Command::Rename || self.functions.contains(&name) { self.rename(name.clone()) }
                    else { format!("cmd:{name}") });
                continue;
            }
            // A word, or the first word of a concatenation such as --file=$x.
            let head = if c.kind() == "concatenation" { c.child(0).unwrap_or(c) } else { c };
            let text = self.text(head);
            if self.v.words == Words::KeepOptions && matches!(head.kind(), "word" | "number") && let Some(option) = option_of(&name, &text) {
                let rest = if head == c { self.join(vec![Part::Lit(text[option.len()..].to_string())]) } else {
                    let kids = children(c);
                    let mut parts = vec![Part::Lit(text[option.len()..].to_string())];
                    for k in &kids[1..] { parts.extend(self.parts(*k)); }
                    self.join(parts)
                };
                skip_value = self.v.subcommand == Subcommand::Listed && takes_value(&name, option);
                out.push(format!("opt:{option}[{rest}]"));
                continue;
            }
            if skip_value { skip_value = false; }
            else if want_sub && c.is_named() && !matches!(c.kind(), "variable_assignment" | "file_redirect" | "herestring_redirect") {
                want_sub = false;
                if c.kind() == "word" && is_plain(&text) { out.push(format!("sub:{text}")); continue; }
            }
            let s = self.node(c);
            if !s.is_empty() { out.push(s); }
        }
        format!("{}({})", n.kind(), out.join(","))
    }
}

fn is_plain(t: &str) -> bool {
    t.starts_with(|c: char| c.is_ascii_alphabetic()) && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// The part of an argument that names an option or a `test` operator, without its value.
fn option_of<'t>(command: &str, t: &'t str) -> Option<&'t str> {
    if command == "test" && matches!(t, "=" | "==" | "!=" | "!" | "\\<" | "\\>" | "\\(" | "\\)") { return Some(t); }
    if !(t.starts_with('-') || t.starts_with('+')) || t.len() < 2 { return None; }
    let end = t.find('=').map_or(t.len(), |i| i + 1);
    Some(t[..end].trim_end_matches(|c: char| c.is_ascii_digit()))
}
