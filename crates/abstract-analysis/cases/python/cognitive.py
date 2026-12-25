def flat(a): //~ sloc, fn flat, in flat
    if a: //~ sloc, in flat, cc +1, cog +1
        return 1 //~ sloc, in flat
    elif not a: //~ sloc, in flat, cc +1, cog +1
        return 2 //~ sloc, in flat
    else: //~ sloc, in flat, cog +1
        return 3 //~ sloc, in flat


def loops(a): //~ sloc, fn loops, in loops
    for x in a: //~ sloc, in loops, cc +1, cog +1
        while x: //~ sloc, in loops, cc +1, cog +2
            if x: //~ sloc, in loops, cc +1, cog +3
                match x: //~ sloc, in loops, cog +4
                    case 1: //~ sloc, in loops, cc +1
                        if x: pass //~ sloc, in loops, cc +1, cog +5


def chain(a): //~ sloc, fn chain, in chain
    for _ in a: //~ sloc, in chain, cc +1, cog +1
        if a: //~ sloc, in chain, cc +1, cog +2
            # a comment before the first statement //~ comment
            if a: pass //~ sloc, in chain, cc +1, cog +3
        elif a if a else a: //~ sloc, in chain, cc +2, cog +3
            if a: pass //~ sloc, in chain, cc +1, cog +3
        else: //~ sloc, in chain, cog +1
            if a: pass //~ sloc, in chain, cc +1, cog +3


def loop_else(a): //~ sloc, fn loop_else, in loop_else
    if a: //~ sloc, in loop_else, cc +1, cog +1
        for x in a: //~ sloc, in loop_else, cc +1, cog +2
            pass //~ sloc, in loop_else
        else: //~ sloc, in loop_else, cog +1
            if a: pass //~ sloc, in loop_else, cc +1, cog +3
        while a: //~ sloc, in loop_else, cc +1, cog +2
            pass //~ sloc, in loop_else
        else: //~ sloc, in loop_else, cog +1
            if a: pass //~ sloc, in loop_else, cc +1, cog +3


def handlers(a): //~ sloc, fn handlers, in handlers
    try: //~ sloc, in handlers
        if a: pass //~ sloc, in handlers, cc +1, cog +1
    except OSError: //~ sloc, in handlers, cc +1, cog +1
        if a: pass //~ sloc, in handlers, cc +1, cog +2
    else: //~ sloc, in handlers, cog +1
        if a: pass //~ sloc, in handlers, cc +1, cog +2
    finally: //~ sloc, in handlers
        if a: pass //~ sloc, in handlers, cc +1, cog +1
    with a: //~ sloc, in handlers
        if a: pass //~ sloc, in handlers, cc +1, cog +1
    if a: //~ sloc, in handlers, cc +1, cog +1
        try: //~ sloc, in handlers
            pass //~ sloc, in handlers
        except: //~ sloc, in handlers, cc +1, cog +2
            pass //~ sloc, in handlers


def ternaries(a, b): //~ sloc, fn ternaries, in ternaries
    1 if a else 2 if b else 3 //~ sloc, in ternaries, cc +2, cog +3
    (1 if a else 2) if b else 3 //~ sloc, in ternaries, cc +2, cog +3
    1 if (a if b else a) else 2 //~ sloc, in ternaries, cc +2, cog +2
    if a: //~ sloc, in ternaries, cc +1, cog +1
        b = 1 if a else 2 //~ sloc, in ternaries, cc +1, cog +2
    if 1 if a else 2: pass //~ sloc, in ternaries, cc +2, cog +2
    [1 if x else 2 for x in a] //~ sloc, in ternaries, cc +2, cog +1


def runs(a, b, c, d): //~ sloc, fn runs, in runs
    a and b and c //~ sloc, in runs, cc +2, cog +1
    a or b or c //~ sloc, in runs, cc +2, cog +1
    a and b or c //~ sloc, in runs, cc +2, cog +2
    a or b and c or d //~ sloc, in runs, cc +3, cog +3
    a and (b and c) and d //~ sloc, in runs, cc +3, cog +1
    a and (b or c) and d //~ sloc, in runs, cc +3, cog +3
    (a and b) or (c and d) //~ sloc, in runs, cc +3, cog +3
    a and not b and c //~ sloc, in runs, cc +2, cog +1
    not (a and b) //~ sloc, in runs, cc +1, cog +1
    a and not (b and c) //~ sloc, in runs, cc +2, cog +2
    a and b and not (c and d) and a //~ sloc, in runs, cc +4, cog +2
    a and f(b and c) and d //~ sloc, in runs, cc +3, cog +2
    a == (b and c) and d //~ sloc, in runs, cc +2, cog +2
    (a and //~ sloc, in runs, cc +1, cog +1
     b or //~ sloc, in runs, cc +1, cog +1
     c) //~ sloc, in runs


def lambdas(a): //~ sloc, fn lambdas, in lambdas
    f = lambda b: ( //~ sloc, in lambdas
        1 if b else 2 //~ sloc, in lambdas, cc +1, cog +2
    ) //~ sloc, in lambdas
    if a: //~ sloc, in lambdas, cc +1, cog +1
        call(lambda: lambda: 1 if a else 2) //~ sloc, in lambdas, cc +1, cog +4


ALONE = lambda a: ( //~ sloc, fn {closure}#1, in {closure}#1
    1 if a else 2, //~ sloc, in {closure}#1, cc +1, cog +1
    lambda b: 1 if b else 2, //~ sloc, fn {closure}#2, in {closure}#2, cc +1, cog +1
) //~ sloc, in {closure}#1
EACH = [lambda a: 1 if a else 2, //~ sloc, fn {closure}#3, in {closure}#3, cc +1, cog +1
        lambda b: 1 if b else 2] //~ sloc, fn {closure}#4, in {closure}#4, cc +1, cog +1


def outer(a): //~ sloc, fn outer, in outer
    if a: //~ sloc, in outer, cc +1, cog +1
        def nested(b): //~ sloc, fn outer.nested, in outer.nested
            if b: pass //~ sloc, in outer.nested, cc +1, cog +1
        class Local: //~ sloc, in outer
            if a: pass //~ sloc, in outer, cc +1, cog +2
    return outer(a) //~ sloc, in outer


@app.route(a if a else 0) //~ sloc
def defaults(b=None, c=1): //~ sloc, fn defaults, in defaults
    return b //~ sloc, in defaults


def mixed(a, b): //~ sloc, fn mixed, in mixed
    match b: //~ sloc, in mixed, cog +1
        case x if (x if a else b): //~ sloc, in mixed, cc +3, cog +2
            pass //~ sloc, in mixed
    assert 1 if a else 2 //~ sloc, in mixed, cc +1, cog +1


def chosen(a=1 if b else 2): pass //~ sloc, fn chosen, in chosen, cc +1, cog +1
