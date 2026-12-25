# The docstring of a module can follow comments //~ comment
r"""A raw docstring.""" //~ comment


class Documented: //~ sloc
    # before the docstring //~ comment
    """The docstring of a class.""" //~ comment
    """A second string is no docstring.""" //~ sloc

    def one_line(self): """The docstring.""" //~ sloc, comment, fn Documented.one_line, in Documented.one_line

    def joined(self): //~ sloc, fn Documented.joined, in Documented.joined
        "Two strings " "read as one." //~ comment
        return 1 //~ sloc, in Documented.joined


async def waits(): //~ sloc, fn waits, in waits
    u'''The docstring of an async function.''' //~ comment


def formatted(): //~ sloc, fn formatted, in formatted
    f"""An f-string is {code}.""" //~ sloc, in formatted


def binary(): //~ sloc, fn binary, in binary
    b"""Bytes are data.""" //~ sloc, in binary


def assigned(): //~ sloc, fn assigned, in assigned
    x = """Not a docstring.""" //~ sloc, in assigned
