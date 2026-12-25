fn conditions(a: bool, b: Option<u8>) { //~ sloc, fn conditions, in conditions
    if a { //~ sloc, in conditions, cc +1, cog +1
    } else if a { //~ sloc, in conditions, cc +1, cog +1
    } else { //~ sloc, in conditions, cog +1
    } //~ sloc, in conditions
    if let Some(x) = b {} //~ sloc, in conditions, cc +1, cog +1
    let Some(y) = b else { //~ sloc, in conditions, cc +1, cog +1
        return; //~ sloc, in conditions
    }; //~ sloc, in conditions
    let z = 1; //~ sloc, in conditions
} //~ sloc, in conditions

fn loops(mut a: bool) { //~ sloc, fn loops, in loops
    for x in 0..2 {} //~ sloc, in loops, cc +1, cog +1
    while a {} //~ sloc, in loops, cc +1, cog +1
    while let Some(x) = next() {} //~ sloc, in loops, cc +1, cog +1
    loop { //~ sloc, in loops, cc +1, cog +1
        break; //~ sloc, in loops
    } //~ sloc, in loops
} //~ sloc, in loops

fn arms(a: u8) { //~ sloc, fn arms, in arms
    match a { //~ sloc, in arms, cog +1
        0 => {} //~ sloc, in arms, cc +1
        // A comment before an arm //~ comment
        1 | 2 => {} //~ sloc, in arms, cc +1
        #[cfg(unix)] //~ sloc, in arms, cc +1
        3 => {} //~ sloc, in arms
        _ => {} //~ sloc, in arms
    } //~ sloc, in arms
    match a { //~ sloc, in arms, cog +1
        x if x > 1 => {} //~ sloc, in arms, cc +1
        x if let Some(y) = f(x) => {} //~ sloc, in arms, cc +2
        x => {} //~ sloc, in arms, cc +1
    } //~ sloc, in arms
    match a {} //~ sloc, in arms, cog +1
} //~ sloc, in arms

fn operators(a: bool, b: bool, c: bool) { //~ sloc, fn operators, in operators
    let x = a && b || c; //~ sloc, in operators, cc +2, cog +2
    let y = a //~ sloc, in operators
        && b; //~ sloc, in operators, cc +1, cog +1
    if a && let Some(z) = f() && c {} //~ sloc, in operators, cc +3, cog +2
} //~ sloc, in operators

fn adds_nothing(a: &&bool) -> Result<(), Error> { //~ sloc, fn adds_nothing, in adds_nothing
    let x = f()?; //~ sloc, in adds_nothing
    assert!(a && b || c); //~ sloc, in adds_nothing
    debug_assert!(if a { b } else { c }); //~ sloc, in adds_nothing
    custom!(match a { _ => loop {} }); //~ sloc, in adds_nothing
    let y = "if a && b { while c {} }"; //~ sloc, in adds_nothing
    let z = &&x; //~ sloc, in adds_nothing
    let w = |a, b| a & b | c; //~ sloc, in adds_nothing
    call(|| {}); //~ sloc, in adds_nothing
    async { x.await }; //~ sloc, in adds_nothing
} //~ sloc, in adds_nothing

macro_rules! branches { //~ sloc
    () => { if a && b {} }; //~ sloc
} //~ sloc

fn owner(a: bool) { //~ sloc, fn owner, in owner
    let f = |x| { //~ sloc, in owner
        if x {} //~ sloc, in owner, cc +1, cog +2
        move |y| y && x //~ sloc, in owner, cc +1, cog +1
    }; //~ sloc, in owner
    fn nested(b: bool) { //~ sloc, fn owner::nested, in owner::nested
        if b {} //~ sloc, in owner::nested, cc +1, cog +1
    } //~ sloc, in owner::nested
    while a {} //~ sloc, in owner, cc +1, cog +1
} //~ sloc, in owner

static OUTSIDE: bool = true && false; //~ sloc

static HANDLER: fn(bool) = |a| if a {}; //~ sloc, fn {closure}#1, in {closure}#1, cc +1, cog +1
