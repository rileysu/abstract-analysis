# Code that `cccc` or `scc` read in another way than our rules, which `just //~ comment
# compare` therefore skips. //~ comment

heredoc() { //~ sloc, fn heredoc, in heredoc
    cat <<E || return //~ sloc, in heredoc, cc +1, cog +1
E //~ sloc, in heredoc
} //~ sloc, in heredoc

quoted() { //~ sloc, fn quoted, in quoted
    a="$(b -F '"')" //~ sloc, in quoted
    # Still a comment. //~ comment
    a='b\' //~ sloc, in quoted
    # Still a comment. //~ comment
    a="$(c //~ sloc, in quoted
        # A comment inside a string. //~ comment
    )" //~ sloc, in quoted
} //~ sloc, in quoted

redirect() { //~ sloc, fn redirect, in redirect
    a || b 2>/dev/null || c //~ sloc, in redirect, cc +2, cog +1
} //~ sloc, in redirect
