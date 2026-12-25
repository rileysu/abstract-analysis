flat() { //~ sloc, fn flat, in flat, lookup flat
    case $1 in //~ sloc, in flat, cog +1
        a) x ;; //~ sloc, in flat, cc +1
        b) y ;; //~ sloc, in flat, cc +1
        *) z ;; //~ sloc, in flat
    esac //~ sloc, in flat
} //~ sloc, in flat

if_in_arm() { //~ sloc, fn if_in_arm, in if_in_arm
    case $1 in //~ sloc, in if_in_arm, cog +1
        a) if b; then :; fi ;; //~ sloc, in if_in_arm, cc +2, cog +2
    esac //~ sloc, in if_in_arm
} //~ sloc, in if_in_arm

operator_beside() { //~ sloc, fn operator_beside, in operator_beside
    a || return //~ sloc, in operator_beside, cc +1, cog +1
    case $1 in //~ sloc, in operator_beside, cog +1
        a) x ;; //~ sloc, in operator_beside, cc +1
    esac //~ sloc, in operator_beside
} //~ sloc, in operator_beside

two_cases() { //~ sloc, fn two_cases, in two_cases
    case $1 in *) ;; esac //~ sloc, in two_cases, cog +1
    case $2 in *) ;; esac //~ sloc, in two_cases, cog +1
} //~ sloc, in two_cases

no_case() { :; } //~ sloc, fn no_case, in no_case

defaulted() { //~ sloc, fn defaulted, in defaulted, lookup defaulted
    local x=${1:-a} //~ sloc, in defaulted
    case $x in a) x | y ;; esac //~ sloc, in defaulted, cc +1, cog +1
} //~ sloc, in defaulted
