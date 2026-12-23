# Rule for a false match

Written before any group was read.

A group is a true match when one shell function could replace every member, taking only the renamed variables and the changed data as parameters.

It is false when any two members differ in one of these.

- a. The name of a command or function they run.
- b. A subcommand, or a command named by an argument, such as `git add` against `git rm`.
- c. An option or operator, such as `-f` against `-d`, or `>` against `>>`.
- d. Code held in a string, such as an awk program, an `eval` string or the body of a git test.
- e. The places where variables are used, once renaming is allowed for. A string whose expansions differ counts here when the string uses a variable set inside the block. Otherwise the whole string is data that a caller could pass.

Words, numbers, paths, messages, patterns and heredoc text without code are data. An option list held as data, such as the words offered by a completion, is data.

A group whose members have the same text, after leaving out indentation, blank lines and comment lines, is true with no reading.
