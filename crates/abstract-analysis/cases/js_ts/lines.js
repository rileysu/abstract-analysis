#!/usr/bin/env node //~ sloc
// Copyright (c) 2026 A license header //~ comment
// An empty line comment follows //~ comment
// //~ comment
<!-- An HTML comment //~ comment
/** A doc comment. */ //~ comment
/* A block comment //~ comment

   over three lines. */ //~ comment
const a = 1 /* trailing */ //~ sloc, comment
const b = "// in a string /* too */" //~ sloc
const c = ` //~ sloc
# neither is this a comment //~ sloc

// nor this` //~ sloc
const d = `${/* but this is */ a}` //~ sloc, comment
const e = /\/\/ a regex/ //~ sloc
function f() { //~ sloc, fn f, in f
    // commented_out() //~ comment
} //~ sloc, in f
