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
