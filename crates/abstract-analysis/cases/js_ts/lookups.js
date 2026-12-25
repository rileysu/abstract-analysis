function flat(a) { //~ sloc, fn flat, in flat, lookup flat
    switch (a) { //~ sloc, in flat, cog +1
        case 0: return f(a) //~ sloc, in flat, cc +1
        case 1: //~ sloc, in flat
        case 2: return a?.b //~ sloc, in flat, cc +1
        default: return null //~ sloc, in flat
    } //~ sloc, in flat
} //~ sloc, in flat

function if_in_arm(a) { //~ sloc, fn if_in_arm, in if_in_arm
    switch (a) { //~ sloc, in if_in_arm, cog +1
        case 0: if (a) {} //~ sloc, in if_in_arm, cc +2, cog +2
    } //~ sloc, in if_in_arm
} //~ sloc, in if_in_arm

function operator_in_arm(a) { //~ sloc, fn operator_in_arm, in operator_in_arm
    switch (a) { //~ sloc, in operator_in_arm, cog +1
        case 0: return a ?? 1 //~ sloc, in operator_in_arm, cc +2
    } //~ sloc, in operator_in_arm
} //~ sloc, in operator_in_arm

function handler_beside(a) { //~ sloc, fn handler_beside, in handler_beside
    try { //~ sloc, in handler_beside
        switch (a) {} //~ sloc, in handler_beside, cog +1
    } catch {} //~ sloc, in handler_beside, cc +1, cog +1
} //~ sloc, in handler_beside

function two_switches(a) { //~ sloc, fn two_switches, in two_switches
    switch (a) {} //~ sloc, in two_switches, cog +1
    switch (a) {} //~ sloc, in two_switches, cog +1
} //~ sloc, in two_switches

function no_switch() {} //~ sloc, fn no_switch, in no_switch
