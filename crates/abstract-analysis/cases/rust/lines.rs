#!/usr/bin/env run-cargo-script //~ sloc
#![allow(dead_code)] //~ sloc

// A line of only a comment
/// A doc comment
//! An inner doc comment
/* A block comment

   /* nested */
*/
#[derive(Debug)] //~ sloc
struct Point { //~ sloc
    x: i32, // a trailing comment //~ sloc
    /* before code */ y: i32, //~ sloc
} //~ sloc

fn strings() -> (&'static str, &'static str) { //~ sloc
    let plain = "first //~ sloc

// inside a string //~ sloc

last"; //~ sloc
    let raw = r#" //~ sloc

/* inside a raw string */ //~ sloc
"#; //~ sloc
    ( //~ sloc
        plain, //~ sloc
        raw, //~ sloc
    ) //~ sloc
} //~ sloc

/* a block comment that ends
before code */ const AFTER: u8 = 1; //~ sloc
const BEFORE: u8 = 2; /* a block comment that starts //~ sloc
after code */
