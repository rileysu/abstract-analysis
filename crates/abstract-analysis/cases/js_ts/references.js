// Code that `cccc` or `scc` read in another way than our rules, which `just //~ comment
// compare` therefore skips. //~ comment

function quotes(a) { //~ sloc, fn quotes, in quotes
    a(/'/, /"/, /`/); //~ sloc, in quotes
    // Still a comment. //~ comment
    a(/[/*]/); //~ sloc, in quotes
    // Still a comment. //~ comment
    a(`one ${`two`}`); //~ sloc, in quotes
    // <?xml> in a comment. //~ comment
} //~ sloc, in quotes

a.type = function contentType(b) { //~ sloc, fn a.type, in a.type
    return mime.contentType(b); //~ sloc, in a.type
}; //~ sloc, in a.type

function headers(a, b) { //~ sloc, fn headers, in headers
    for (const x of a ? a : b) {} //~ sloc, in headers, cc +2, cog +2
} //~ sloc, in headers

function runs(a, b, c, d) { //~ sloc, fn runs, in runs
    return a || (b && c) || d; //~ sloc, in runs, cc +3, cog +3
} //~ sloc, in runs
