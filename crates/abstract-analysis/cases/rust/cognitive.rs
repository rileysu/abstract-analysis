fn flat(a: bool) -> u8 { //~ sloc, fn flat, in flat
    if a { //~ sloc, in flat, cc +1, cog +1
        1 //~ sloc, in flat
    } else if !a { //~ sloc, in flat, cc +1, cog +1
        2 //~ sloc, in flat
    } else { //~ sloc, in flat, cog +1
        3 //~ sloc, in flat
    } //~ sloc, in flat
} //~ sloc, in flat

fn loops(a: Option<u8>) { //~ sloc, fn loops, in loops
    for x in 0..3 { //~ sloc, in loops, cc +1, cog +1
        while x > 0 { //~ sloc, in loops, cc +1, cog +2
            loop { //~ sloc, in loops, cc +1, cog +3
                while let Some(y) = a { //~ sloc, in loops, cc +1, cog +4
                    if let Some(z) = a {} //~ sloc, in loops, cc +1, cog +5
                } //~ sloc, in loops
            } //~ sloc, in loops
        } //~ sloc, in loops
    } //~ sloc, in loops
    if true {} //~ sloc, in loops, cc +1, cog +1
} //~ sloc, in loops

fn arms(a: u8, b: bool) { //~ sloc, fn arms, in arms
    match a { //~ sloc, in arms, cog +1
        0 if b => {} //~ sloc, in arms, cc +1
        1 | 2 => { //~ sloc, in arms, cc +1
            match a { //~ sloc, in arms, cog +2
                _ => {} //~ sloc, in arms
            } //~ sloc, in arms
        } //~ sloc, in arms
        _ => {} //~ sloc, in arms, cc +1
    } //~ sloc, in arms
} //~ sloc, in arms

fn chain(a: bool) { //~ sloc, fn chain, in chain
    for _ in 0..1 { //~ sloc, in chain, cc +1, cog +1
        if a { //~ sloc, in chain, cc +1, cog +2
            if a {} //~ sloc, in chain, cc +1, cog +3
        } else if a { //~ sloc, in chain, cc +1, cog +1
            if a {} //~ sloc, in chain, cc +1, cog +3
        } else { //~ sloc, in chain, cog +1
            if a {} //~ sloc, in chain, cc +1, cog +3
        } //~ sloc, in chain
    } //~ sloc, in chain
} //~ sloc, in chain

fn heads(a: bool) { //~ sloc, fn heads, in heads
    if match a { _ => a } {} //~ sloc, in heads, cc +1, cog +2
    for _ in if a { 0 } else { 1 }..2 {} //~ sloc, in heads, cc +2, cog +3
    match if a { 1 } else { 2 } { _ => {} } //~ sloc, in heads, cc +1, cog +3
} //~ sloc, in heads

fn runs(a: bool, b: bool, c: bool, d: bool) { //~ sloc, fn runs, in runs
    a && b && c; //~ sloc, in runs, cc +2, cog +1
    a || b || c; //~ sloc, in runs, cc +2, cog +1
    a && b || c; //~ sloc, in runs, cc +2, cog +2
    a && b || c && d; //~ sloc, in runs, cc +3, cog +3
    a && (b && c) && d; //~ sloc, in runs, cc +3, cog +1
    a && (b || c) && d; //~ sloc, in runs, cc +3, cog +3
    (a && b) || (c && d); //~ sloc, in runs, cc +3, cog +3
    a && !b && c; //~ sloc, in runs, cc +2, cog +1
    !(a && b); //~ sloc, in runs, cc +1, cog +1
    a && !(b && c); //~ sloc, in runs, cc +2, cog +2
    a && b && !(c && d) && a; //~ sloc, in runs, cc +4, cog +2
    a && f(b && c) && d; //~ sloc, in runs, cc +3, cog +2
    a == (b && c) && d; //~ sloc, in runs, cc +2, cog +2
    a && //~ sloc, in runs, cc +1, cog +1
        b || //~ sloc, in runs, cc +1, cog +1
        c; //~ sloc, in runs
    if a && b {} //~ sloc, in runs, cc +2, cog +2
    if a && let Some(x) = y && b {} //~ sloc, in runs, cc +3, cog +2
    if (a || b) && let Some(x) = y {} //~ sloc, in runs, cc +3, cog +3
    match a { x if a && b => {} _ => {} } //~ sloc, in runs, cc +3, cog +2
    let none = || &&a; //~ sloc, in runs
    assert!(a && b); //~ sloc, in runs
} //~ sloc, in runs

fn jumps() { //~ sloc, fn jumps, in jumps
    'outer: loop { //~ sloc, in jumps, cc +1, cog +1
        break; //~ sloc, in jumps
        continue; //~ sloc, in jumps
        break 'outer; //~ sloc, in jumps, cog +1
        continue 'outer; //~ sloc, in jumps, cog +1
        break 1; //~ sloc, in jumps
    } //~ sloc, in jumps
} //~ sloc, in jumps

fn early(a: Option<u8>) { //~ sloc, fn early, in early
    let Some(x) = a else { //~ sloc, in early, cc +1, cog +1
        if true {} //~ sloc, in early, cc +1, cog +2
        return; //~ sloc, in early
    }; //~ sloc, in early
    for _ in 0..x { //~ sloc, in early, cc +1, cog +1
        let Some(y) = a else { break }; //~ sloc, in early, cc +1, cog +1
    } //~ sloc, in early
} //~ sloc, in early

fn closures(a: bool) { //~ sloc, fn closures, in closures
    if a {} //~ sloc, in closures, cc +1, cog +1
    let f = |b| { //~ sloc, in closures
        if b {} //~ sloc, in closures, cc +1, cog +2
        let g = |c| if c { 1 } else { 2 }; //~ sloc, in closures, cc +1, cog +4
    }; //~ sloc, in closures
    if a { //~ sloc, in closures, cc +1, cog +1
        call(|| if a {}); //~ sloc, in closures, cc +1, cog +3
    } //~ sloc, in closures
    if a {} //~ sloc, in closures, cc +1, cog +1
} //~ sloc, in closures

static ALONE: fn(bool) = |a| { //~ sloc, fn {closure}#1, in {closure}#1
    if a {} //~ sloc, in {closure}#1, cc +1, cog +1
    call(|b| { //~ sloc, fn {closure}#2, in {closure}#2
        if b {} //~ sloc, in {closure}#2, cc +1, cog +1
    }); //~ sloc, in {closure}#2
}; //~ sloc, in {closure}#1

fn outer(a: bool) { //~ sloc, fn outer, in outer
    if a { //~ sloc, in outer, cc +1, cog +1
        fn nested(b: bool) { //~ sloc, fn outer::nested, in outer::nested
            if b {} //~ sloc, in outer::nested, cc +1, cog +1
        } //~ sloc, in outer::nested
        let f = || { //~ sloc, in outer
            fn inside(c: bool) { if c {} } //~ sloc, fn outer::inside, in outer::inside, cc +1, cog +1
        }; //~ sloc, in outer
    } //~ sloc, in outer
} //~ sloc, in outer

async fn nothing(a: Option<u8>) -> Option<u8> { //~ sloc, fn nothing, in nothing
    let b = a?; //~ sloc, in nothing
    assert!(if b > 0 { true } else { false }); //~ sloc, in nothing
    unsafe { async { nothing(a).await } }; //~ sloc, in nothing
    'block: { nothing(a) } //~ sloc, in nothing
} //~ sloc, in nothing

const OUTSIDE: u8 = if true { 1 } else { 0 }; //~ sloc

fn holds() { //~ sloc, fn holds, in holds
    struct S; //~ sloc, in holds
    impl S { //~ sloc, in holds
        const A: u8 = if true { 1 } else { 0 }; //~ sloc, in holds, cc +1, cog +2
    } //~ sloc, in holds
    mod inner { //~ sloc, in holds
        const B: u8 = if true { 1 } else { 0 }; //~ sloc, in holds, cc +1, cog +2
    } //~ sloc, in holds
    trait T { //~ sloc, in holds
        const C: u8 = if true { 1 } else { 0 }; //~ sloc, in holds, cc +1, cog +2
    } //~ sloc, in holds
} //~ sloc, in holds

fn deep(a: Option<u8>) { //~ sloc, fn deep, in deep
    if true { //~ sloc, in deep, cc +1, cog +1
        for x in 0..1 { //~ sloc, in deep, cc +1, cog +2
            if let Some(y) = a { //~ sloc, in deep, cc +1, cog +3
                if true {} //~ sloc, in deep, cc +1, cog +4
            } //~ sloc, in deep
        } //~ sloc, in deep
    } //~ sloc, in deep
} //~ sloc, in deep

fn mixed(a: bool, b: u8) -> Option<u8> { //~ sloc, fn mixed, in mixed
    match b { //~ sloc, in mixed, cog +1
        x if if a { x > 1 } else { false } => {} //~ sloc, in mixed, cc +2, cog +3
        _ => {} //~ sloc, in mixed, cc +1
    } //~ sloc, in mixed
    f(if a { 1 } else { 2 })?; //~ sloc, in mixed, cc +1, cog +2
    None //~ sloc, in mixed
} //~ sloc, in mixed
