#!/usr/bin/env run-cargo-script //~ sloc
#![allow(dead_code)] //~ sloc

// A line of only a comment //~ comment
/// A doc comment //~ comment
//! An inner doc comment //~ comment
/* A block comment //~ comment

   /* nested */ //~ comment
*/ //~ comment
#[derive(Debug)] //~ sloc
struct Point { //~ sloc
    x: i32, // a trailing comment //~ sloc, comment
    /* before code */ y: i32, //~ sloc, comment
} //~ sloc

fn strings() -> (&'static str, &'static str) { //~ sloc, fn strings, in strings
    let plain = "first //~ sloc, in strings

// inside a string //~ sloc, in strings

last"; //~ sloc, in strings
    let raw = r#" //~ sloc, in strings

/* inside a raw string */ //~ sloc, in strings
"#; //~ sloc, in strings
    ( //~ sloc, in strings
        plain, //~ sloc, in strings
        raw, //~ sloc, in strings
    ) //~ sloc, in strings
} //~ sloc, in strings

/* a block comment that ends //~ comment
before code */ const AFTER: u8 = 1; //~ sloc, comment
const BEFORE: u8 = 2; /* a block comment that starts //~ sloc, comment
after code */ //~ comment
