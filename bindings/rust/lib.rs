//! This crate provides Rust language support for the [tree-sitter][] parsing library.
//!
//! Typically, you will use the [LANGUAGE][] constant to add this language to a
//! tree-sitter [Parser][], and then use the parser to parse some code:
//!
//! ```
//! use tree_sitter::Parser;
//!
//! let code = r#"
//! fn double(x: i32) -> i32 {
//!     x * 2
//! }
//! "#;
//! let mut parser = Parser::new();
//! let language = tree_sitter_rust::LANGUAGE;
//! parser
//!     .set_language(&language.into())
//!     .expect("Error loading Rust parser");
//! let tree = parser.parse(code, None).unwrap();
//! assert!(!tree.root_node().has_error());
//! ```
//!
//! [Parser]: https://docs.rs/tree-sitter/*/tree_sitter/struct.Parser.html
//! [tree-sitter]: https://tree-sitter.github.io/

use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_rust() -> *const ();
}

/// The tree-sitter [`LanguageFn`][LanguageFn] for this grammar.
///
/// [LanguageFn]: https://docs.rs/tree-sitter-language/*/tree_sitter_language/struct.LanguageFn.html
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_rust) };

/// The content of the [`node-types.json`][] file for this grammar.
///
/// [`node-types.json`]: https://tree-sitter.github.io/tree-sitter/using-parsers#static-node-types
pub const NODE_TYPES: &str = include_str!("../../src/node-types.json");

/// The syntax highlighting query for this language.
pub const HIGHLIGHTS_QUERY: &str = include_str!("../../queries/highlights.scm");

/// The injections query for this language.
pub const INJECTIONS_QUERY: &str = include_str!("../../queries/injections.scm");

/// The symbol tagging query for this language.
pub const TAGS_QUERY: &str = include_str!("../../queries/tags.scm");

#[cfg(test)]
mod tests {
    #[test]
    fn test_can_load_grammar() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading Rust parser");
    }

    #[test]
    fn test_insert_break_value_after_comment() {
        use tree_sitter::{InputEdit, Parser, Point};

        let mut parser = Parser::new();
        parser.set_language(&super::LANGUAGE.into()).unwrap();
        let source = "fn f() { loop { break /* comment */ ; } }";
        let start = source.find(';').unwrap();

        for value in ["[1]", "[1, 2]", "[].iter()", "-1", "&x"] {
            let mut tree = parser.parse(source, None).unwrap();
            let mut edited = source.to_owned();
            edited.insert_str(start, value);
            let end = start + value.len();
            tree.edit(&InputEdit {
                start_byte: start,
                old_end_byte: start,
                new_end_byte: end,
                start_position: Point::new(0, start),
                old_end_position: Point::new(0, start),
                new_end_position: Point::new(0, end),
            });
            let incremental = parser.parse(&edited, Some(&tree)).unwrap();
            let fresh = parser.parse(&edited, None).unwrap();
            assert!(!fresh.root_node().has_error(), "{edited}");
            assert_eq!(
                incremental.root_node().to_sexp(),
                fresh.root_node().to_sexp(),
                "{edited}"
            );
        }
    }
}
