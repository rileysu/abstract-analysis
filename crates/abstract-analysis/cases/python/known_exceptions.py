"""The word `lazy` of Python 3.15 before an import changes no value.""" //~ comment
lazy import os //~ sloc
lazy from a.b import c as d  # why //~ sloc, comment
lazy from __future__ import annotations //~ sloc
lazy from . import ( //~ sloc
    e, //~ sloc
) //~ sloc

if os: //~ sloc
    lazy import f //~ sloc
    lazy from g import h //~ sloc
else: //~ sloc
    pass //~ sloc

lazy = 1; lazy import i //~ sloc


def after(): //~ sloc, fn after, in after
    return lazy //~ sloc, in after
