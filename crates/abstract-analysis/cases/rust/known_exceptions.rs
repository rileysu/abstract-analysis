fn decisions(a: bool, b: bool) { //~ sloc, fn decisions, in decisions
    if a && str![] && b {} //~ sloc, in decisions, cc +3, cog +2
    if a == str!["x"] { //~ sloc, in decisions, cc +1, cog +1
        if b || c == str![["x"]] {} //~ sloc, in decisions, cc +2, cog +3
    } else if a == str!("x") { //~ sloc, in decisions, cc +1, cog +1
    } else { //~ sloc, in decisions, cog +1
        f(str!["x", "y"]); //~ sloc, in decisions
    } //~ sloc, in decisions
    for x in str![] { //~ sloc, in decisions, cc +1, cog +1
        if x {} //~ sloc, in decisions, cc +1, cog +2
    } //~ sloc, in decisions
    let f = || if a == str![] {}; //~ sloc, in decisions, cc +1, cog +2
} //~ sloc, in decisions

fn table(a: u8) -> X { //~ sloc, fn table, in table, lookup table
    match a { //~ sloc, in table, cog +1
        0 => f(str![[r#" //~ sloc, in table, cc +1
// inside a string //~ sloc, in table

if a && b {} //~ sloc, in table
"#]]), //~ sloc, in table
        1 => str![ //~ sloc, in table, cc +1
            // a comment //~ comment
            "x" //~ sloc, in table
        ], //~ sloc, in table
        _ => f(str![]), //~ sloc, in table
    } //~ sloc, in table
} //~ sloc, in table

fn outer() { //~ sloc, fn outer, in outer
    f(str![]); //~ sloc, in outer
    fn nested() { f(str![]) } //~ sloc, fn outer::nested, in outer::nested
} //~ sloc, in outer
