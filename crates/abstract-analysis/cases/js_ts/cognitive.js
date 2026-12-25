function nesting(a) { //~ sloc, fn nesting, in nesting
    for (const x of a) { //~ sloc, in nesting, cc +1, cog +1
        while (x) { //~ sloc, in nesting, cc +1, cog +2
            do { //~ sloc, in nesting, cc +1, cog +3
                if (x) { //~ sloc, in nesting, cc +1, cog +4
                    switch (x) { //~ sloc, in nesting, cog +5
                        case 1: //~ sloc, in nesting, cc +1
                            x ? 1 : 2 //~ sloc, in nesting, cc +1, cog +6
                    } //~ sloc, in nesting
                } //~ sloc, in nesting
            } while (x) //~ sloc, in nesting
        } //~ sloc, in nesting
    } //~ sloc, in nesting
    if (a) if (a) a() //~ sloc, in nesting, cc +2, cog +3
} //~ sloc, in nesting

function chain(a) { //~ sloc, fn chain, in chain
    for (;;) { //~ sloc, in chain, cc +1, cog +1
        if (a) { //~ sloc, in chain, cc +1, cog +2
            if (a) {} //~ sloc, in chain, cc +1, cog +3
        } else if (a ? a : a) { //~ sloc, in chain, cc +2, cog +3
            if (a) {} //~ sloc, in chain, cc +1, cog +3
        } else /* between */ { //~ sloc, comment, in chain, cog +1
            if (a) {} //~ sloc, in chain, cc +1, cog +3
        } //~ sloc, in chain
    } //~ sloc, in chain
    if (a) a(); else for (;;) {} //~ sloc, in chain, cc +2, cog +4
    if (a) { //~ sloc, in chain, cc +1, cog +1
    } else { //~ sloc, in chain, cog +1
        if (a) {} //~ sloc, in chain, cc +1, cog +2
    } //~ sloc, in chain
} //~ sloc, in chain

function handlers(a) { //~ sloc, fn handlers, in handlers
    try { //~ sloc, in handlers
        if (a) {} //~ sloc, in handlers, cc +1, cog +1
    } catch { //~ sloc, in handlers, cc +1, cog +1
        if (a) {} //~ sloc, in handlers, cc +1, cog +2
    } finally { //~ sloc, in handlers
        if (a) {} //~ sloc, in handlers, cc +1, cog +1
    } //~ sloc, in handlers
    if (a) { //~ sloc, in handlers, cc +1, cog +1
        try {} catch (error) {} //~ sloc, in handlers, cc +1, cog +2
    } //~ sloc, in handlers
} //~ sloc, in handlers

function ternaries(a, b) { //~ sloc, fn ternaries, in ternaries
    a ? 1 : b ? 2 : 3 //~ sloc, in ternaries, cc +2, cog +3
    ;(a ? 1 : 2) ? 3 : 4 //~ sloc, in ternaries, cc +2, cog +2
    a ? (b ? 1 : 2) : 3 //~ sloc, in ternaries, cc +2, cog +3
} //~ sloc, in ternaries

function jumps() { //~ sloc, fn jumps, in jumps
    outer: for (;;) { //~ sloc, in jumps, cc +1, cog +1
        for (;;) { //~ sloc, in jumps, cc +1, cog +2
            break outer //~ sloc, in jumps, cog +1
            continue outer //~ sloc, in jumps, cog +1
            break //~ sloc, in jumps
            continue //~ sloc, in jumps
        } //~ sloc, in jumps
    } //~ sloc, in jumps
    block: { break block } //~ sloc, in jumps, cog +1
} //~ sloc, in jumps

function runs(a, b, c, d) { //~ sloc, fn runs, in runs
    a && b && c //~ sloc, in runs, cc +2, cog +1
    a || b || c //~ sloc, in runs, cc +2, cog +1
    a && b || c //~ sloc, in runs, cc +2, cog +2
    a || b && c || d //~ sloc, in runs, cc +3, cog +3
    a && (b && c) && d //~ sloc, in runs, cc +3, cog +1
    a && (b || c) && d //~ sloc, in runs, cc +3, cog +3
    a && !b && c //~ sloc, in runs, cc +2, cog +1
    a && !(b && c) //~ sloc, in runs, cc +2, cog +2
    a && f(b && c) && d //~ sloc, in runs, cc +3, cog +2
    a && (b ?? c) && d //~ sloc, in runs, cc +3, cog +1
    a ?? (b && c) //~ sloc, in runs, cc +2, cog +1
    ;(a && //~ sloc, in runs, cc +1, cog +1
      b || //~ sloc, in runs, cc +1, cog +1
      c) //~ sloc, in runs
} //~ sloc, in runs

function callbacks(a) { //~ sloc, fn callbacks, in callbacks
    a.map(x => x ? 1 : 2) //~ sloc, in callbacks, cc +1, cog +2
    if (a) { //~ sloc, in callbacks, cc +1, cog +1
        f(() => function () { a ? 1 : 2 }) //~ sloc, in callbacks, cc +1, cog +4
        function nested() { if (a) {} } //~ sloc, fn callbacks.nested, in callbacks.nested, cc +1, cog +1
        const assigned = () => a ? 1 : 2 //~ sloc, fn callbacks.assigned, in callbacks.assigned, cc +1, cog +1
        const object = { method() { if (a) {} } } //~ sloc, fn callbacks.object.method, in callbacks.object.method, cc +1, cog +1
    } //~ sloc, in callbacks
    return callbacks(a) //~ sloc, in callbacks
} //~ sloc, in callbacks

run("alone", () => { //~ sloc, fn run("alone"), in run("alone")
    if (a) {} //~ sloc, in run("alone"), cc +1, cog +1
    each(b => b ? 1 : 2) //~ sloc, fn run("alone") > {closure}#1, in run("alone") > {closure}#1, cc +1, cog +1
}) //~ sloc, in run("alone")

function deep(a) { //~ sloc, fn deep, in deep
    if (a) { //~ sloc, in deep, cc +1, cog +1
        for (const x of a) { //~ sloc, in deep, cc +1, cog +2
            for (const key in x) { //~ sloc, in deep, cc +1, cog +3
                if (key) {} //~ sloc, in deep, cc +1, cog +4
            } //~ sloc, in deep
        } //~ sloc, in deep
    } //~ sloc, in deep
} //~ sloc, in deep

function mixed(a, b, c) { //~ sloc, fn mixed, in mixed
    a?.f(b ? 1 : 2) //~ sloc, in mixed, cc +1, cog +1
    a ?? (b ? 1 : 2) //~ sloc, in mixed, cc +2, cog +1
    a ??= b ? 1 : 2 //~ sloc, in mixed, cc +2, cog +1
    console.assert(a ? b : c) //~ sloc, in mixed, cc +1, cog +1
    with (a) { if (b) {} } //~ sloc, in mixed, cc +1, cog +1
} //~ sloc, in mixed

function chosen(a = b ? 1 : 2) {} //~ sloc, fn chosen, in chosen, cc +1, cog +1
