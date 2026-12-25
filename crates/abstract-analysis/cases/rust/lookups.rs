fn flat(a: u8) -> Option<u8> { //~ sloc, fn flat, in flat, lookup flat
    let x = f()?; //~ sloc, in flat
    match a { //~ sloc, in flat, cog +1
        0 => g()?, //~ sloc, in flat
        1 => x, //~ sloc, in flat, cc +1
        _ => return None, //~ sloc, in flat, cc +1
    }; //~ sloc, in flat
    Some(x) //~ sloc, in flat
} //~ sloc, in flat

fn guarded(a: u8) { //~ sloc, fn guarded, in guarded
    match a { //~ sloc, in guarded, cog +1
        x if x > 1 => {} //~ sloc, in guarded, cc +1
        _ => {} //~ sloc, in guarded, cc +1
    } //~ sloc, in guarded
} //~ sloc, in guarded

fn if_in_arm(a: u8) { //~ sloc, fn if_in_arm, in if_in_arm
    match a { //~ sloc, in if_in_arm, cog +1
        0 => if b {} //~ sloc, in if_in_arm, cc +1, cog +2
        _ => {} //~ sloc, in if_in_arm, cc +1
    } //~ sloc, in if_in_arm
} //~ sloc, in if_in_arm

fn two_matches(a: u8) { //~ sloc, fn two_matches, in two_matches
    match a { _ => {} } //~ sloc, in two_matches, cog +1
    match a { _ => {} } //~ sloc, in two_matches, cog +1
} //~ sloc, in two_matches

fn no_match() {} //~ sloc, fn no_match, in no_match

fn in_closure(a: u8) { //~ sloc, fn in_closure, in in_closure, lookup in_closure
    call(|| match a { _ => {} }); //~ sloc, in in_closure, cog +2
} //~ sloc, in in_closure

fn around(a: u8) { //~ sloc, fn around, in around, lookup around
    fn inside(b: bool) { if b {} } //~ sloc, fn around::inside, in around::inside, cc +1, cog +1
    match a { _ => {} } //~ sloc, in around, cog +1
} //~ sloc, in around
