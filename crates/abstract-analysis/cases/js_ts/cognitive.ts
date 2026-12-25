// A non-null `!` is no negation. The grammar also reads `a && b! >= 0` as //~ comment
// `(a && b)! >= 0`, which must not break the run of `&&`. //~ comment
function inBounds(a: boolean, b?: number) { //~ sloc, fn inBounds, in inBounds
    return a && b! >= 0 && b! < 10 && a; //~ sloc, in inBounds, cc +3, cog +1
} //~ sloc, in inBounds

function grouped(a: boolean, b?: boolean) { //~ sloc, fn grouped, in grouped
    return (a && b)! && !(a && b)!; //~ sloc, in grouped, cc +3, cog +2
} //~ sloc, in grouped

// The grammar takes what follows `b` here for a part of `(a && b)`. //~ comment
function wrapped(a: any, b: any, c: any, d: any) { //~ sloc, fn wrapped, in wrapped
    a && b as any && c; //~ sloc, in wrapped, cc +2, cog +1
    a && b satisfies any && c; //~ sloc, in wrapped, cc +2, cog +1
    a && b!.c && d; //~ sloc, in wrapped, cc +2, cog +1
    a && b!.c() && d; //~ sloc, in wrapped, cc +2, cog +1
    a && b![0] && d; //~ sloc, in wrapped, cc +2, cog +1
    a && b!`c` && d; //~ sloc, in wrapped, cc +2, cog +1
    a && b!++ && d; //~ sloc, in wrapped, cc +2, cog +1
    a && b!.c!.d() as any > 1 && d; //~ sloc, in wrapped, cc +2, cog +1
    a || b && c!.d && a || d; //~ sloc, in wrapped, cc +4, cog +3
    a && b!.c || d; //~ sloc, in wrapped, cc +2, cog +2
    a && b!.f(c && d) && a; //~ sloc, in wrapped, cc +3, cog +2
    a && (b || c)!.d && a; //~ sloc, in wrapped, cc +3, cog +2
    a && b as any ? c && d as any : d; //~ sloc, in wrapped, cc +3, cog +3
} //~ sloc, in wrapped

// A type changes no value, so parentheses with one are like those without. //~ comment
function typed(a: any, b: any, c: any) { //~ sloc, fn typed, in typed
    (a && b) as any && c; //~ sloc, in typed, cc +2, cog +1
    a && (b && c as any) && a; //~ sloc, in typed, cc +3, cog +1
    a && <any>(b && c); //~ sloc, in typed, cc +2, cog +1
    a && !(b && c as any); //~ sloc, in typed, cc +2, cog +2
} //~ sloc, in typed
