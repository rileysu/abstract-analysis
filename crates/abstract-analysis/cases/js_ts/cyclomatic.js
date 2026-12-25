function conditions(a, b) { //~ sloc, fn conditions, in conditions
    if (a) { //~ sloc, in conditions, cc +1, cog +1
    } else if (b) { //~ sloc, in conditions, cc +1, cog +1
    } else { //~ sloc, in conditions, cog +1
    } //~ sloc, in conditions
    const x = a ? 1 : 2 //~ sloc, in conditions, cc +1, cog +1
} //~ sloc, in conditions

async function loops(a) { //~ sloc, fn loops, in loops
    for (let i = 0; i < a; i++) {} //~ sloc, in loops, cc +1, cog +1
    for (;;) { break } //~ sloc, in loops, cc +1, cog +1
    for (const key in a) {} //~ sloc, in loops, cc +1, cog +1
    for (const value of a) {} //~ sloc, in loops, cc +1, cog +1
    for await (const value of a) {} //~ sloc, in loops, cc +1, cog +1
    while (a) { continue } //~ sloc, in loops, cc +1, cog +1
    do {} while (a) //~ sloc, in loops, cc +1, cog +1
} //~ sloc, in loops

function handlers(a) { //~ sloc, fn handlers, in handlers
    try { //~ sloc, in handlers
        throw a //~ sloc, in handlers
    } catch (error) { //~ sloc, in handlers, cc +1, cog +1
    } finally { //~ sloc, in handlers
    } //~ sloc, in handlers
} //~ sloc, in handlers

function arms(a) { //~ sloc, fn arms, in arms
    switch (a) { //~ sloc, in arms, cog +1
        case 0: //~ sloc, in arms, cc +1
            break //~ sloc, in arms
        case 1: //~ sloc, in arms
        // a comment between labels //~ comment
        case 2: //~ sloc, in arms, cc +1
            break //~ sloc, in arms
        case 3: //~ sloc, in arms
        default: //~ sloc, in arms
            break //~ sloc, in arms
    } //~ sloc, in arms
    switch (a) { //~ sloc, in arms, cog +1
        default: //~ sloc, in arms
        case 4: //~ sloc, in arms
        case 5: //~ sloc, in arms
            break //~ sloc, in arms
        case 6: { //~ sloc, in arms, cc +1
        } //~ sloc, in arms
        case 7: //~ sloc, in arms, cc +1
    } //~ sloc, in arms
    switch (a) { case 1: case 2: f() } //~ sloc, in arms, cc +1, cog +1
    switch (a) { default: case 8: } //~ sloc, in arms, cog +1
} //~ sloc, in arms

function operators(a, b, c) { //~ sloc, fn operators, in operators
    a && b //~ sloc, in operators, cc +1, cog +1
    a || b //~ sloc, in operators, cc +1, cog +1
    a ?? b //~ sloc, in operators, cc +1
    a &&= b //~ sloc, in operators, cc +1, cog +1
    a ||= b //~ sloc, in operators, cc +1, cog +1
    a ??= b //~ sloc, in operators, cc +1
    a ||= b && c //~ sloc, in operators, cc +2, cog +2
} //~ sloc, in operators

function adds_nothing(a, b) { //~ sloc, fn adds_nothing, in adds_nothing
    a?.b?.c //~ sloc, in adds_nothing
    a?.[0] //~ sloc, in adds_nothing
    a?.() //~ sloc, in adds_nothing
    console.assert(a) //~ sloc, in adds_nothing
    const { c = 3, ...rest } = a //~ sloc, in adds_nothing
    with (a) {} //~ sloc, in adds_nothing
    try {} finally {} //~ sloc, in adds_nothing
    const text = "a && b" + /a||b/ + 'if (a)' //~ sloc, in adds_nothing
    eval("a ? b : c") //~ sloc, in adds_nothing
    a += !a & b | a ^ (a < b) //~ sloc, in adds_nothing
} //~ sloc, in adds_nothing

function defaults(a = 1, { b = 2 } = {}) {} //~ sloc, fn defaults, in defaults
function parsed_as_code(a, b) { //~ sloc, fn parsed_as_code, in parsed_as_code
    `${a || b} ${a ? 1 : 2}` //~ sloc, in parsed_as_code, cc +2, cog +2
} //~ sloc, in parsed_as_code
const outside = a ? b && c : d //~ sloc
