// A non-null `!` is no negation. The grammar also reads `a && b! >= 0` as //~ comment
// `(a && b)! >= 0`, which must not break the run of `&&`. //~ comment
function inBounds(a: boolean, b?: number) { //~ sloc, fn inBounds, in inBounds
    return a && b! >= 0 && b! < 10 && a; //~ sloc, in inBounds, cc +3, cog +1
} //~ sloc, in inBounds

function grouped(a: boolean, b?: boolean) { //~ sloc, fn grouped, in grouped
    return (a && b)! && !(a && b)!; //~ sloc, in grouped, cc +3, cog +2
} //~ sloc, in grouped
