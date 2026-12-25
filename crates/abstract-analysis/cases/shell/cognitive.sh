nesting() { //~ sloc, fn nesting, in nesting
    for x in a; do //~ sloc, in nesting, cc +1, cog +1
        while b; do //~ sloc, in nesting, cc +1, cog +2
            until c; do //~ sloc, in nesting, cc +1, cog +3
                if d; then //~ sloc, in nesting, cc +1, cog +4
                    case $x in //~ sloc, in nesting, cog +5
                        a) if e; then :; fi ;; //~ sloc, in nesting, cc +2, cog +6
                        *) if e; then :; fi ;; //~ sloc, in nesting, cc +1, cog +6
                    esac //~ sloc, in nesting
                fi //~ sloc, in nesting
            done //~ sloc, in nesting
        done //~ sloc, in nesting
    done //~ sloc, in nesting
    select x in a; do //~ sloc, in nesting, cc +1, cog +1
        for ((;;)); do //~ sloc, in nesting, cc +1, cog +2
            if a; then :; fi //~ sloc, in nesting, cc +1, cog +3
        done //~ sloc, in nesting
    done //~ sloc, in nesting
    for ((i = 0; i < 1; i++)) { //~ sloc, in nesting, cc +1, cog +1
        if a; then :; fi //~ sloc, in nesting, cc +1, cog +2
    } //~ sloc, in nesting
} //~ sloc, in nesting

chain() { //~ sloc, fn chain, in chain
    for x in a; do //~ sloc, in chain, cc +1, cog +1
        if a; then //~ sloc, in chain, cc +1, cog +2
            # a comment before the first command //~ comment
            : //~ sloc, in chain
            if a; then :; fi //~ sloc, in chain, cc +1, cog +3
        elif b && c; then //~ sloc, in chain, cc +2, cog +2
            if a; then :; fi //~ sloc, in chain, cc +1, cog +3
        else //~ sloc, in chain, cog +1
            : //~ sloc, in chain
            if a; then :; fi //~ sloc, in chain, cc +1, cog +3
        fi //~ sloc, in chain
    done //~ sloc, in chain
} //~ sloc, in chain

else_if() { //~ sloc, fn else_if, in else_if
    if a; then //~ sloc, in else_if, cc +1, cog +1
        : //~ sloc, in else_if
    else //~ sloc, in else_if, cog +1
        if b; then //~ sloc, in else_if, cc +1, cog +2
            : //~ sloc, in else_if
        else //~ sloc, in else_if, cog +1
            : //~ sloc, in else_if
        fi //~ sloc, in else_if
    fi //~ sloc, in else_if
} //~ sloc, in else_if

ternaries() { //~ sloc, fn ternaries, in ternaries
    (( x = a ? (b ? 1 : 2) : 3 )) //~ sloc, in ternaries, cc +2, cog +3
    (( x = a ? 1 : b ? 2 : 3 )) //~ sloc, in ternaries, cc +2, cog +3
    (( x = (a ? 1 : 2) ? 3 : 4 )) //~ sloc, in ternaries, cc +2, cog +2
    if a; then (( x = b ? 1 : 2 )); fi //~ sloc, in ternaries, cc +2, cog +3
} //~ sloc, in ternaries

jumps() { //~ sloc, fn jumps, in jumps
    for x in a; do //~ sloc, in jumps, cc +1, cog +1
        while b; do //~ sloc, in jumps, cc +1, cog +2
            break 2 //~ sloc, in jumps, cog +1
            continue 2 //~ sloc, in jumps, cog +1
            break 3 //~ sloc, in jumps, cog +1
            continue "2" //~ sloc, in jumps, cog +1
            break 1 //~ sloc, in jumps
            continue 1 //~ sloc, in jumps
            break //~ sloc, in jumps
            continue //~ sloc, in jumps
            break "$n" //~ sloc, in jumps
            echo 2 //~ sloc, in jumps
        done //~ sloc, in jumps
    done //~ sloc, in jumps
} //~ sloc, in jumps

flat() { //~ sloc, fn flat, in flat
    (if a; then :; fi) //~ sloc, in flat, cc +1, cog +1
    x=$(if a; then :; fi) //~ sloc, in flat, cc +1, cog +1
    a | while read -r x; do //~ sloc, in flat, cc +1, cog +1
        ( //~ sloc, in flat
            if a; then :; fi //~ sloc, in flat, cc +1, cog +2
        ) //~ sloc, in flat
    done //~ sloc, in flat
    { if a; then :; fi; } >log //~ sloc, in flat, cc +1, cog +1
    if a; then b; fi | c //~ sloc, in flat, cc +1, cog +1
    flat //~ sloc, in flat
} //~ sloc, in flat

body_is_if() if a; then //~ sloc, fn body_is_if, in body_is_if, cc +1, cog +1
    if b; then :; fi //~ sloc, in body_is_if, cc +1, cog +2
fi //~ sloc, in body_is_if

outer() { //~ sloc, fn outer, in outer
    if a; then //~ sloc, in outer, cc +1, cog +1
        inner() { //~ sloc, fn outer.inner, in outer.inner
            if b; then :; fi //~ sloc, in outer.inner, cc +1, cog +1
        } //~ sloc, in outer.inner
        if c; then :; fi //~ sloc, in outer, cc +1, cog +2
    fi //~ sloc, in outer
} //~ sloc, in outer

runs() { //~ sloc, fn runs, in runs
    [ a -a b -o c ] //~ sloc, in runs, cc +2, cog +2
    [ a -o b -a c ] //~ sloc, in runs, cc +2, cog +2
    [ a -a b -a c ] //~ sloc, in runs, cc +2, cog +1
    [ a -o b -o c ] //~ sloc, in runs, cc +2, cog +1
    [ a -a b ] && [ c -a d ] //~ sloc, in runs, cc +3, cog +3
    a && { b && c; } //~ sloc, in runs, cc +2, cog +2
    a && (b && c) //~ sloc, in runs, cc +2, cog +2
} //~ sloc, in runs

stars() { //~ sloc, fn stars, in stars, lookup stars
    case $1 in //~ sloc, in stars, cog +1
        **) x ;; //~ sloc, in stars, cc +1
    esac //~ sloc, in stars
} //~ sloc, in stars

deep() { //~ sloc, fn deep, in deep
    if a; then //~ sloc, in deep, cc +1, cog +1
        for x in a; do //~ sloc, in deep, cc +1, cog +2
            select y in b; do //~ sloc, in deep, cc +1, cog +3
                if c; then :; fi //~ sloc, in deep, cc +1, cog +4
            done //~ sloc, in deep
        done //~ sloc, in deep
    fi //~ sloc, in deep
} //~ sloc, in deep

mixed() { //~ sloc, fn mixed, in mixed
    x=${x:-$(if a; then :; fi)} //~ sloc, in mixed, cc +1, cog +1
} //~ sloc, in mixed

# A redirect or heredoc belongs to one command, so it ends no run. //~ comment
redirects() { //~ sloc, fn redirects, in redirects
    a && b >x && c //~ sloc, in redirects, cc +2, cog +1
    a || b >&2 || c //~ sloc, in redirects, cc +2, cog +1
    a && b 2>&1 && c && d //~ sloc, in redirects, cc +3, cog +1
    a && b >x || c && d >y && e //~ sloc, in redirects, cc +4, cog +3
    a && cat <<E && b //~ sloc, in redirects, cc +2, cog +1
text //~ sloc, in redirects
E //~ sloc, in redirects
    a && b 2>/dev/null | c && d //~ sloc, in redirects, cc +2, cog +1
    a || b 2>&1 | c || d //~ sloc, in redirects, cc +2, cog +1
    a && b >x | c || d //~ sloc, in redirects, cc +2, cog +2
    a && b >x | c >y && d //~ sloc, in redirects, cc +2, cog +1
    a && cat <<E | c && d //~ sloc, in redirects, cc +2, cog +1
text //~ sloc, in redirects
E //~ sloc, in redirects
    a | { b && c; } && d //~ sloc, in redirects, cc +2, cog +2
} //~ sloc, in redirects
