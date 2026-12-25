#!/usr/bin/env python3 //~ sloc
# Copyright (c) 2026 A license header //~ comment
"""A module docstring. //~ comment

# still the docstring //~ comment
""" //~ comment

# A line of only a comment //~ comment
import os  # a trailing comment //~ sloc, comment
TEXT = """first //~ sloc

# inside a string //~ sloc
last""" //~ sloc
"""A string that is not first is no docstring.""" //~ sloc
pair = (1, //~ sloc
        2 //~ sloc
) //~ sloc
total = 1 + \ //~ sloc
    2 //~ sloc
# def commented_out(): pass //~ comment
# //~ comment

if os: //~ sloc
    """Not a docstring either.""" //~ sloc
