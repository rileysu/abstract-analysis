greet() { //~ sloc, fn greet, in greet
    # a comment is no source line //~ comment

    echo hi //~ sloc, in greet
} //~ sloc, in greet
function old { //~ sloc, fn old, in old
    : //~ sloc, in old
} //~ sloc, in old
function both() { :; } //~ sloc, fn both, in both
spaced () //~ sloc, fn spaced, in spaced
{ //~ sloc, in spaced
    : //~ sloc, in spaced
} //~ sloc, in spaced
sub() ( //~ sloc, fn sub, in sub
    : //~ sloc, in sub
) //~ sloc, in sub
tested() [[ -n $1 ]] //~ sloc, fn tested, in tested
chosen() if a; then //~ sloc, fn chosen, in chosen, cc +1, cog +1
    : //~ sloc, in chosen
fi //~ sloc, in chosen

logged() { //~ sloc, fn logged, in logged
    cat <<END //~ sloc, in logged
# in the function //~ sloc, in logged

END //~ sloc, in logged
} >>log 2>&1 //~ sloc, in logged
lib::a-b.c() { :; } //~ sloc, fn lib::a-b.c, in lib::a-b.c

outer() { //~ sloc, fn outer, in outer
    inner() { //~ sloc, fn outer.inner, in outer.inner
        : //~ sloc, in outer.inner
    } //~ sloc, in outer.inner
    echo //~ sloc, in outer
} //~ sloc, in outer

greet() { :; } //~ sloc, fn greet#2, in greet#2
echo outside //~ sloc
greet //~ sloc

around() { within() { :; }; } //~ sloc, fn around, fn around.within, in around.within
