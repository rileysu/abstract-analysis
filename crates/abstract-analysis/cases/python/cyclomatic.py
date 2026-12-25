def conditions(a, b): //~ sloc, fn conditions, in conditions
    if a: //~ sloc, in conditions, cc +1, cog +1
        pass //~ sloc, in conditions
    elif b: //~ sloc, in conditions, cc +1, cog +1
        pass //~ sloc, in conditions
    else: //~ sloc, in conditions, cog +1
        pass //~ sloc, in conditions
    x = 1 if a else 2 //~ sloc, in conditions, cc +1, cog +1


def loops(a): //~ sloc, fn loops, in loops
    for x in a: //~ sloc, in loops, cc +1, cog +1
        break //~ sloc, in loops
    else: //~ sloc, in loops, cog +1
        pass //~ sloc, in loops
    while a: //~ sloc, in loops, cc +1, cog +1
        continue //~ sloc, in loops
    else: //~ sloc, in loops, cog +1
        pass //~ sloc, in loops


async def later(a): //~ sloc, fn later, in later
    async for x in a: //~ sloc, in later, cc +1, cog +1
        pass //~ sloc, in later
    async with a as b: //~ sloc, in later
        return [x async for x in b if x] //~ sloc, in later, cc +2


def comprehensions(a): //~ sloc, fn comprehensions, in comprehensions
    [x for x in a] //~ sloc, in comprehensions, cc +1
    {x for x in a if x} //~ sloc, in comprehensions, cc +2
    {k: v for k in a for v in k if v if k} //~ sloc, in comprehensions, cc +4
    sum(x for x in a if x) //~ sloc, in comprehensions, cc +2
    [x //~ sloc, in comprehensions
     for x in a //~ sloc, in comprehensions, cc +1
     if x and a] //~ sloc, in comprehensions, cc +2, cog +1


def handlers(): //~ sloc, fn handlers, in handlers
    try: //~ sloc, in handlers
        pass //~ sloc, in handlers
    except ValueError: //~ sloc, in handlers, cc +1, cog +1
        pass //~ sloc, in handlers
    except (KeyError, OSError) as error: //~ sloc, in handlers, cc +1, cog +1
        pass //~ sloc, in handlers
    except: //~ sloc, in handlers, cc +1, cog +1
        pass //~ sloc, in handlers
    else: //~ sloc, in handlers, cog +1
        pass //~ sloc, in handlers
    finally: //~ sloc, in handlers
        pass //~ sloc, in handlers
    try: //~ sloc, in handlers
        pass //~ sloc, in handlers
    except* TypeError: //~ sloc, in handlers, cc +1, cog +1
        pass //~ sloc, in handlers


def arms(a, b): //~ sloc, fn arms, in arms
    match a: //~ sloc, in arms, cog +1
        case 0: //~ sloc, in arms, cc +1
            pass //~ sloc, in arms
        case 1 | 2: //~ sloc, in arms, cc +1
            pass //~ sloc, in arms
        case -1: //~ sloc, in arms, cc +1
            pass //~ sloc, in arms
        case b.c: //~ sloc, in arms, cc +1
            pass //~ sloc, in arms
        case [x]: //~ sloc, in arms, cc +1
            pass //~ sloc, in arms
        case Point(x=0): //~ sloc, in arms, cc +1
            pass //~ sloc, in arms
        case x, y: //~ sloc, in arms, cc +1
            pass //~ sloc, in arms
        case x,: //~ sloc, in arms, cc +1
            pass //~ sloc, in arms
        case 3, _: //~ sloc, in arms, cc +1
            pass //~ sloc, in arms
        case x if x > 1: //~ sloc, in arms, cc +2
            pass //~ sloc, in arms
        case _ if b: //~ sloc, in arms, cc +2
            pass //~ sloc, in arms
        case x if x and b: //~ sloc, in arms, cc +3, cog +1
            pass //~ sloc, in arms
        case other: //~ sloc, in arms
            pass //~ sloc, in arms
    match a: //~ sloc, in arms, cog +1
        case _: //~ sloc, in arms
            pass //~ sloc, in arms


def operators(a, b, c): //~ sloc, fn operators, in operators
    x = a and b or c //~ sloc, in operators, cc +2, cog +2
    y = (a //~ sloc, in operators
         and b) //~ sloc, in operators, cc +1, cog +1


def adds_nothing(a, b): //~ sloc, fn adds_nothing, in adds_nothing
    assert a, "message" //~ sloc, in adds_nothing
    with open(a) as f: //~ sloc, in adds_nothing
        pass //~ sloc, in adds_nothing
    try: //~ sloc, in adds_nothing
        raise ValueError from a //~ sloc, in adds_nothing
    finally: //~ sloc, in adds_nothing
        pass //~ sloc, in adds_nothing
    text = "if a and b: while c" //~ sloc, in adds_nothing
    eval("x if a else b") //~ sloc, in adds_nothing
    not a //~ sloc, in adds_nothing
    a & b | a ^ b //~ sloc, in adds_nothing
    a < b < a //~ sloc, in adds_nothing
    async_call(lambda: 0) //~ sloc, in adds_nothing


def parsed_as_code(a, b): //~ sloc, fn parsed_as_code, in parsed_as_code
    assert a and b //~ sloc, in parsed_as_code, cc +1, cog +1
    f"{a or b} {1 if a else 2}" //~ sloc, in parsed_as_code, cc +2, cog +2


OUTSIDE = 1 if True and False else 0 //~ sloc
HANDLER = lambda a: a if a else 0 //~ sloc, fn {closure}#1, in {closure}#1, cc +1, cog +1
