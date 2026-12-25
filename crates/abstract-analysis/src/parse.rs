//! Turns source text into the syntax trees that measures read, and rejects the
//! text that has a parse error.

use std::path::{Path, PathBuf};

use tree_sitter::{Node, Parser, Tree};
use vec1::{Vec1, vec1};

use crate::{
    files::SourceFile,
    language::{Construct, Syntax},
    report::ParseErrorLocation,
};

/// A file that holds no parse error, other than the known exceptions when they
/// are accepted. Measures read code only through this type.
pub(crate) struct ParsedFile {
    path: PathBuf,
    syntax: &'static dyn Syntax,
    source: Vec<u8>,
    tree: Tree,
}

impl ParsedFile {
    /// The parsed file, or every parse error in it.
    pub(crate) fn check(
        file: SourceFile,
        known_exceptions: bool,
    ) -> Result<Self, Vec1<ParseErrorLocation>> {
        let SourceFile {
            path,
            language,
            content: mut source,
        } = file;
        let syntax = language.syntax();
        // A byte order mark is not code, and would make its line look like code.
        if source.starts_with(b"\xEF\xBB\xBF") {
            source.drain(..3);
        }
        if let Err(error) = str::from_utf8(&source) {
            let before = &source[..error.valid_up_to()];
            let line = 1 + before.iter().filter(|byte| **byte == b'\n').count();
            return Err(vec1![ParseErrorLocation { path, line }]);
        }
        let mut parser = Parser::new();
        parser
            .set_language(&syntax.grammar(path.extension()))
            .expect("grammars are built for this tree-sitter version");
        let tree = parser
            .parse(&source, None)
            .expect("a parser with a language and no time limit returns a tree");
        let mut errors = errors(tree.root_node());
        if known_exceptions && !errors.is_empty() {
            let tokens = tokens(syntax, tree.root_node(), &source);
            errors.retain(|error| {
                !(error.is_error() && syntax.is_known_exception(*error, &tokens, &source))
            });
        }
        let locations = errors
            .into_iter()
            .map(|error| ParseErrorLocation {
                path: path.clone(),
                line: error.start_position().row + 1,
            })
            .collect();
        match Vec1::try_from_vec(locations) {
            Ok(locations) => Err(locations),
            Err(_) => Ok(Self {
                path,
                syntax,
                source,
                tree,
            }),
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn syntax(&self) -> &'static dyn Syntax {
        self.syntax
    }

    pub(crate) fn source(&self) -> &[u8] {
        &self.source
    }

    pub(crate) fn tree(&self) -> &Tree {
        &self.tree
    }
}

/// The outermost `ERROR` and `MISSING` nodes. The parser can also mark a node
/// as having an error and show no such node under it, and then the smallest
/// marked node stands for the error.
fn errors(root: Node) -> Vec<Node> {
    let mut errors = Vec::new();
    let mut marked = Vec::from_iter(root.has_error().then_some(root));
    let mut cursor = root.walk();
    // A stack, since code can nest too deeply to recurse over.
    while let Some(node) = marked.pop() {
        if node.is_error() || node.is_missing() {
            errors.push(node);
            continue;
        }
        let found = marked.len();
        marked.extend(
            node.children(&mut cursor)
                .filter(|child| child.has_error() || child.is_missing()),
        );
        if marked.len() == found {
            errors.push(node);
        }
    }
    errors
}

/// The tokens in file order, without comments. A string literal is one token.
fn tokens<'tree>(syntax: &dyn Syntax, root: Node<'tree>, source: &[u8]) -> Vec<Node<'tree>> {
    let mut tokens = Vec::new();
    let mut cursor = root.walk();
    loop {
        let node = cursor.node();
        let construct = syntax.construct(node, source);
        // Only a string literal or a comment stops the walk, since a construct
        // such as a function holds tokens of its own.
        let leaf = matches!(
            construct,
            Some(Construct::Comment | Construct::StringLiteral)
        );
        if !leaf && cursor.goto_first_child() {
            continue;
        }
        if construct != Some(Construct::Comment) {
            tokens.push(node);
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return tokens;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No input was found that makes the Rust grammar do this, so the test uses
    /// the Python grammar, which leaves a missing newline out of the tree.
    #[test]
    fn a_marked_tree_with_no_error_node_has_an_error() {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_python::LANGUAGE.into())
            .unwrap();
        let tree = parser.parse("bco>ntinuecrate ove", None).unwrap();
        let root = tree.root_node();

        let errors = errors(root);

        assert_eq!(errors.len(), 1, "{}", root.to_sexp());
        assert!(!errors[0].is_error() && !errors[0].is_missing());
    }
}
