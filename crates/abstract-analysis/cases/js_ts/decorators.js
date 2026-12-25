class Cart { //~ sloc
    @log //~ sloc
    add() {} //~ sloc, fn Cart.add, in Cart.add
    @bound //~ sloc
    // between two decorators //~ comment
    @log("remove", { at: 1 }) //~ sloc
    static async remove(item) { //~ sloc, fn Cart.remove, in Cart.remove
    } //~ sloc, in Cart.remove
    @log @bound //~ sloc
    total() {} //~ sloc, fn Cart.total, in Cart.total
    @log clear() {} //~ sloc, fn Cart.clear, in Cart.clear
} //~ sloc

function outer() { //~ sloc, fn outer, in outer
    class Local { //~ sloc, in outer
        @log //~ sloc, in outer
        run() {} //~ sloc, fn outer.Local.run, in outer.Local.run
    } //~ sloc, in outer
} //~ sloc, in outer

class Store { //~ sloc
    @log(a ?? b, c && d) //~ sloc
    add() {} //~ sloc, fn Store.add, in Store.add
    @log(a ? b : c) flat() {} //~ sloc, fn Store.flat, in Store.flat
} //~ sloc

// A decision in a decorator counts toward the function around the class. //~ comment
function wrap() { //~ sloc, fn wrap, in wrap
    class Local { //~ sloc, in wrap
        @log(a || b) //~ sloc, in wrap, cc +1, cog +1
        run() { //~ sloc, fn wrap.Local.run, in wrap.Local.run
            if (a) {} //~ sloc, in wrap.Local.run, cc +1, cog +1
        } //~ sloc, in wrap.Local.run
        @when(() => e ?? f) //~ sloc, in wrap, cc +1
        stop() {} //~ sloc, fn wrap.Local.stop, in wrap.Local.stop
    } //~ sloc, in wrap
} //~ sloc, in wrap

class Lazy { //~ sloc
    @when(() => e ?? f) //~ sloc, fn Lazy.{closure}#1, in Lazy.{closure}#1, cc +1
    go() {} //~ sloc, fn Lazy.go, in Lazy.go
} //~ sloc
