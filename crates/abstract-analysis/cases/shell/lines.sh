#!/usr/bin/env bash //~ sloc
# Copyright (c) 2026 A license header //~ comment

# A line of only a comment //~ comment
#! a comment that looks like a shebang //~ comment
# //~ comment
x=1 # a trailing comment //~ sloc, comment
# echo commented out //~ comment

if [ -n "$x" ]; then //~ sloc
    : # punctuation and a comment //~ sloc, comment
fi //~ sloc
{ //~ sloc
    echo "${#x}" "$#" a#b //~ sloc
} //~ sloc
text="first //~ sloc

# inside a string //~ sloc
last" //~ sloc
single='first //~ sloc

# inside a string //~ sloc
last' //~ sloc
cat <<END //~ sloc
# not a comment //~ sloc

  # nor this //~ sloc
$x //~ sloc
# after an expansion //~ sloc
END //~ sloc
cat <<-'END' | sort # a comment on the line //~ sloc, comment
	# quoted //~ sloc
	$(x && y) //~ sloc
	END //~ sloc
# after the heredoc //~ comment
echo a \ //~ sloc
    b //~ sloc
