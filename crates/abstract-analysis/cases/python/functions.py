"""Every `def` is a function, and a lambda is unnamed.""" //~ comment
import app //~ sloc


@app.route( //~ sloc
    "/", //~ sloc
) //~ sloc
def decorated( //~ sloc, fn decorated, in decorated
    value,  # the signature counts //~ sloc, comment, in decorated
) -> int: //~ sloc, in decorated
    # a comment is no source line //~ comment

    return value //~ sloc, in decorated
    # nor is one after the body //~ comment


class Cart: //~ sloc
    total = lambda self: 0 //~ sloc, fn Cart.{closure}#1, in Cart.{closure}#1

    @property //~ sloc
    def size(self): //~ sloc, fn Cart.size, in Cart.size
        return 1 //~ sloc, in Cart.size

    @size.setter //~ sloc
    def size(self, value): //~ sloc, fn Cart.size#2, in Cart.size#2
        pass //~ sloc, in Cart.size#2

    async def add(self, item): //~ sloc, fn Cart.add, in Cart.add
        pass //~ sloc, in Cart.add

    class Line: //~ sloc
        def price(self): pass //~ sloc, fn Cart.Line.price, in Cart.Line.price


def outer(): //~ sloc, fn outer, in outer
    a = 1 //~ sloc, in outer
    @app.cached //~ sloc, in outer
    def nested(): //~ sloc, fn outer.nested, in outer.nested
        def deeper(): pass //~ sloc, fn outer.nested.deeper, in outer.nested.deeper
        return deeper //~ sloc, in outer.nested
    assigned = lambda x: ( //~ sloc, in outer
        lambda y: x + y //~ sloc, in outer
    ) //~ sloc, in outer
    class Local: //~ sloc, in outer
        kept = lambda: 1 //~ sloc, in outer
        def method(self): pass //~ sloc, fn outer.Local.method, in outer.Local.method
    return a //~ sloc, in outer


module_level = lambda x: call( //~ sloc, fn {closure}#1, in {closure}#1
    x, //~ sloc, in {closure}#1
    lambda y: ( //~ sloc, fn {closure}#2, in {closure}#2
        y //~ sloc, in {closure}#2
    ), //~ sloc, in {closure}#2
) //~ sloc, in {closure}#1
both = lambda: 1, lambda: 2 //~ sloc, fn {closure}#3, fn {closure}#4, in {closure}#3


def stub(x: int) -> str: ... //~ sloc, fn stub, in stub
def defaulted(key=lambda x: x): pass //~ sloc, fn defaulted, in defaulted
