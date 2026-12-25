conditions() { //~ sloc, fn conditions, in conditions
    if a; then //~ sloc, in conditions, cc +1, cog +1
        : //~ sloc, in conditions
    elif b; then //~ sloc, in conditions, cc +1, cog +1
        : //~ sloc, in conditions
    else //~ sloc, in conditions, cog +1
        : //~ sloc, in conditions
    fi //~ sloc, in conditions
    (( x = a ? 1 : 2 )) //~ sloc, in conditions, cc +1, cog +1
    y=$(( a > 1 ? b : c )) //~ sloc, in conditions, cc +1, cog +1
} //~ sloc, in conditions

loops() { //~ sloc, fn loops, in loops
    for x in a b; do :; done //~ sloc, in loops, cc +1, cog +1
    for x; do :; done //~ sloc, in loops, cc +1, cog +1
    for ((i = 0; i < 3; i++)); do :; done //~ sloc, in loops, cc +1, cog +1
    while a; do :; done //~ sloc, in loops, cc +1, cog +1
    until a; do :; done //~ sloc, in loops, cc +1, cog +1
    select x in a b; do :; done //~ sloc, in loops, cc +1, cog +1
} //~ sloc, in loops

operators() { //~ sloc, fn operators, in operators
    a && b //~ sloc, in operators, cc +1, cog +1
    a || return 1 //~ sloc, in operators, cc +1, cog +1
    [ -f x ] && a //~ sloc, in operators, cc +1, cog +1
    a && b && c //~ sloc, in operators, cc +2, cog +1
    a && b || c //~ sloc, in operators, cc +2, cog +2
    a || b && c || d //~ sloc, in operators, cc +3, cog +3
    ! a && b | c && d //~ sloc, in operators, cc +2, cog +1
    a && //~ sloc, in operators, cc +1, cog +1
        b || //~ sloc, in operators, cc +1, cog +1
        c //~ sloc, in operators
    [[ -n $a && -n $b ]] //~ sloc, in operators, cc +1, cog +1
    [[ $a == *.sh || $b =~ ^x || -z $c ]] //~ sloc, in operators, cc +2, cog +1
    (( a || b )) //~ sloc, in operators, cc +1, cog +1
    [[ a && (b && c) ]] //~ sloc, in operators, cc +2, cog +1
    [[ ! (a && b) ]] //~ sloc, in operators, cc +1, cog +1
    [[ a && ! (b && c) ]] //~ sloc, in operators, cc +2, cog +2
    (( a && b && !(c && d) && e )) //~ sloc, in operators, cc +4, cog +2
    cat <<END && a //~ sloc, in operators, cc +1, cog +1
text && more //~ sloc, in operators
END //~ sloc, in operators
} //~ sloc, in operators

brackets() { //~ sloc, fn brackets, in brackets
    [ a -a b ] //~ sloc, in brackets, cc +1, cog +1
    [ a -o b ] //~ sloc, in brackets, cc +1, cog +1
    [ -f x -a -f y -a -f z ] //~ sloc, in brackets, cc +2, cog +1
    [ -z "$a" -o -z "$b" -o -z "$c" ] //~ sloc, in brackets, cc +2, cog +1
    [ "$a" = b -a "$c" != d -a e ] //~ sloc, in brackets, cc +2, cog +1
    [ $# -gt 0 -a $# -lt 3 -a -n "$1" ] //~ sloc, in brackets, cc +2, cog +1
    [ ! -f a -a ! -d b -a -e c ] //~ sloc, in brackets, cc +2, cog +1
    [ a -a b ] && [ c -a d ] //~ sloc, in brackets, cc +3, cog +3
    [ -a file ] //~ sloc, in brackets
    [ -o noclobber ] //~ sloc, in brackets
    test -f a -a -f b -o -f c //~ sloc, in brackets
} //~ sloc, in brackets

arms() { //~ sloc, fn arms, in arms, lookup arms
    case $1 in //~ sloc, in arms, cog +1
        a) x ;; //~ sloc, in arms, cc +1
        b | c) x ;; //~ sloc, in arms, cc +1
        (d) x ;; //~ sloc, in arms, cc +1
        "*") x ;; //~ sloc, in arms, cc +1
        *.txt) x ;; //~ sloc, in arms, cc +1
        *"/m") x ;; //~ sloc, in arms, cc +1
        *" n "* | o) x ;; //~ sloc, in arms, cc +1
        p | *"q"*) x ;; //~ sloc, in arms, cc +1
        *$(r)) x ;; //~ sloc, in arms, cc +1
        e) ;; //~ sloc, in arms, cc +1
        f) x ;& //~ sloc, in arms, cc +1
        g) x ;;& //~ sloc, in arms, cc +1
        h) ;& //~ sloc, in arms
        i) x ;; //~ sloc, in arms, cc +1
        *) x ;; //~ sloc, in arms
    esac //~ sloc, in arms
} //~ sloc, in arms

catch_all() { //~ sloc, fn catch_all, in catch_all
    case $1 in j | *) x ;; esac //~ sloc, in catch_all, cog +1
    case $1 in //~ sloc, in catch_all, cog +1
        k) ;& //~ sloc, in catch_all
        *) x ;; //~ sloc, in catch_all
    esac //~ sloc, in catch_all
    case $1 in l) x; esac //~ sloc, in catch_all, cc +1, cog +1
    case $1 in (*) x ;; esac //~ sloc, in catch_all, cog +1
    case $1 in *| s) x ;; esac //~ sloc, in catch_all, cog +1
} //~ sloc, in catch_all

adds_nothing() { //~ sloc, fn adds_nothing, in adds_nothing
    x=${x:-y} //~ sloc, in adds_nothing
    y=${x:=$z} //~ sloc, in adds_nothing
    ! a //~ sloc, in adds_nothing
    a | b |& c //~ sloc, in adds_nothing
    x=$(a) //~ sloc, in adds_nothing
    (a; b) //~ sloc, in adds_nothing
    { a; b; } & //~ sloc, in adds_nothing
    (( a & b | c )) //~ sloc, in adds_nothing
    trap 'a && b || c' EXIT //~ sloc, in adds_nothing
    trap "if a; then b; fi" INT //~ sloc, in adds_nothing
    eval 'for x in y; do :; done' //~ sloc, in adds_nothing
    echo "a && b" //~ sloc, in adds_nothing
    return 1 //~ sloc, in adds_nothing
    adds_nothing //~ sloc, in adds_nothing
} //~ sloc, in adds_nothing

parsed_as_code() { //~ sloc, fn parsed_as_code, in parsed_as_code
    x=$(a && b) //~ sloc, in parsed_as_code, cc +1, cog +1
    echo "$(a || b)" //~ sloc, in parsed_as_code, cc +1, cog +1
    x=${x:-$(a || b)} //~ sloc, in parsed_as_code, cc +1, cog +1
    cat <<END //~ sloc, in parsed_as_code
$(a && b) //~ sloc, in parsed_as_code, cc +1, cog +1
END //~ sloc, in parsed_as_code
} //~ sloc, in parsed_as_code

if a && b; then :; fi //~ sloc
