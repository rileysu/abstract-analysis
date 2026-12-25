//! Turns source text into the syntax trees that measures read.

use std::path::{Path, PathBuf};

use tree_sitter::{Parser, Tree};

use crate::{files::SourceFile, language::Language};

pub(crate) struct ParsedFile {
    path: PathBuf,
    language: Language,
    source: Vec<u8>,
    tree: Tree,
}

impl ParsedFile {
    pub(crate) fn new(file: SourceFile) -> Self {
        let SourceFile {
            path,
            language,
            content: mut source,
        } = file;
        // A byte order mark is not code, and would make its line look like code.
        if source.starts_with(b"\xEF\xBB\xBF") {
            source.drain(..3);
        }
        let mut parser = Parser::new();
        parser
            .set_language(&language.grammar())
            .expect("grammars are built for this tree-sitter version");
        let tree = parser
            .parse(&source, None)
            .expect("a parser with a language and no time limit returns a tree");
        Self {
            path,
            language,
            source,
            tree,
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn language(&self) -> Language {
        self.language
    }

    pub(crate) fn source(&self) -> &[u8] {
        &self.source
    }

    pub(crate) fn tree(&self) -> &Tree {
        &self.tree
    }
}
