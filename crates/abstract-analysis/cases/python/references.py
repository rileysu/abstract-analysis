# Code that `cccc` or `scc` read in another way than our rules, which `just //~ comment
# compare` therefore skips. //~ comment

def fails(a): //~ sloc, fn fails, in fails
    try: //~ sloc, in fails
        a() //~ sloc, in fails
    except E: //~ sloc, in fails, cc +1, cog +1
        pass //~ sloc, in fails
    else: //~ sloc, in fails, cog +1
        pass //~ sloc, in fails

def single(): //~ sloc, fn single, in single
    "A docstring in one pair of quotes." //~ comment

def trailed(): //~ sloc, fn trailed, in trailed
    """Followed by a comment."""  # here //~ comment

def data(): //~ sloc, fn data, in data
    return f( //~ sloc, in data
        """no docstring""" //~ sloc, in data
    ) //~ sloc, in data

def raw(): //~ sloc, fn raw, in raw
    a = r"one\"two" //~ sloc, in raw
    # Still a comment. //~ comment

def headers(a, b): //~ sloc, fn headers, in headers
    for x in (b if a else a): //~ sloc, in headers, cc +2, cog +2
        pass //~ sloc, in headers

def runs(a, b, c, d): //~ sloc, fn runs, in runs
    return a or (b and c) or d //~ sloc, in runs, cc +3, cog +3
