// Code that `cccc` or `scc` read in another way than our rules, which `just //~ comment
// compare` therefore skips. //~ comment

fn bare_names(a: Option<u8>, e: E) { //~ sloc, fn bare_names, in bare_names
    use E::*; //~ sloc, in bare_names
    match e { //~ sloc, in bare_names, cog +1
        A => 1, //~ sloc, in bare_names
        B => 2, //~ sloc, in bare_names, cc +1
        C => 3, //~ sloc, in bare_names, cc +1
    }; //~ sloc, in bare_names
    match a { //~ sloc, in bare_names, cog +1
        Some(1) => 1, //~ sloc, in bare_names
        None => 2, //~ sloc, in bare_names, cc +1
        other => 3, //~ sloc, in bare_names, cc +1
    }; //~ sloc, in bare_names
} //~ sloc, in bare_names

fn new() -> Vec<u8> { //~ sloc, fn new, in new
    Vec::new() //~ sloc, in new
} //~ sloc, in new

fn headers(a: bool, b: u8) { //~ sloc, fn headers, in headers
    for _ in match b { 0 => x, _ => y } {} //~ sloc, in headers, cc +2, cog +2
    while if a { a } else { !a } {} //~ sloc, in headers, cc +2, cog +3
} //~ sloc, in headers

fn runs(a: bool, b: bool, c: bool, d: bool) -> bool { //~ sloc, fn runs, in runs
    let _ = a || (b && c) || d; //~ sloc, in runs, cc +3, cog +3
    (a || (b && c)) || d //~ sloc, in runs, cc +3, cog +3
} //~ sloc, in runs

fn quotes() -> (char, u8) { //~ sloc, fn quotes, in quotes
    ('"', b'"') //~ sloc, in quotes
    // Still a comment. //~ comment
} //~ sloc, in quotes
