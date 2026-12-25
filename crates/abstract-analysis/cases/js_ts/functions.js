import app from "app" //~ sloc

function declared(a) { //~ sloc, fn declared, in declared
    return a //~ sloc, in declared
} //~ sloc, in declared
function* generated() {} //~ sloc, fn generated, in generated
async function later() {} //~ sloc, fn later, in later

const arrow = () => 0 //~ sloc, fn arrow, in arrow
let expression = async function () {} //~ sloc, fn expression, in expression
var generator = function* () {} //~ sloc, fn generator, in generator
const renamed = function inner() {} //~ sloc, fn renamed, in renamed
later.handler = () => 0 //~ sloc, fn later.handler, in later.handler
module.exports = function () {} //~ sloc, fn module.exports, in module.exports
cache ||= () => 0 //~ sloc, fn cache, in cache
const wrapped = (() => 0) //~ sloc, fn wrapped, in wrapped
export default () => 0 //~ sloc, fn default, in default

const cart = { //~ sloc
    total: () => 0, //~ sloc, fn cart.total, in cart.total
    add(item) {}, //~ sloc, fn cart.add, in cart.add
    count: function () {}, //~ sloc, fn cart.count, in cart.count
    nested: { clear() {} }, //~ sloc, fn cart.nested.clear, in cart.nested.clear
} //~ sloc

class Cart { //~ sloc
    total = () => 0 //~ sloc, fn Cart.total, in Cart.total
    static make = function () {} //~ sloc, fn Cart.make, in Cart.make
    constructor() { //~ sloc, fn Cart.constructor, in Cart.constructor
        this.on = () => 0 //~ sloc, fn Cart.constructor.this.on, in Cart.constructor.this.on
    } //~ sloc, in Cart.constructor
    get size() { return 1 } //~ sloc, fn Cart.size, in Cart.size
    set size(value) {} //~ sloc, fn Cart.size#2, in Cart.size#2
    static async add() {} //~ sloc, fn Cart.add, in Cart.add
    #secret() {} //~ sloc, fn Cart.#secret, in Cart.#secret
    "quoted name"() {} //~ sloc, fn Cart."quoted name", in Cart."quoted name"
    [Symbol.iterator]() {} //~ sloc, fn Cart.[Symbol.iterator], in Cart.[Symbol.iterator]
} //~ sloc
const Shop = class { open() {} } //~ sloc, fn Shop.open, in Shop.open

function outer(items) { //~ sloc, fn outer, in outer
    const named = item => item //~ sloc, fn outer.named, in outer.named
    items.map(item => //~ sloc, in outer
        item) //~ sloc, in outer
    items.forEach(function each(item) {}) //~ sloc, in outer
    function nested() { //~ sloc, fn outer.nested, in outer.nested
        function deeper() {} //~ sloc, fn outer.nested.deeper, in outer.nested.deeper
    } //~ sloc, in outer.nested
} //~ sloc, in outer

items.map(item => item) //~ sloc, fn {closure}#1, in {closure}#1
(function main() {})() //~ sloc, fn {closure}#2, in {closure}#2
const made = useCallback(() => 0) //~ sloc, fn {closure}#3, in {closure}#3

describe("cart", () => { //~ sloc, fn describe("cart"), in describe("cart")
    beforeEach(() => {}) //~ sloc, fn describe("cart") > {closure}#1, in describe("cart") > {closure}#1
    it("adds an item", () => { //~ sloc, fn describe("cart") > it("adds an item"), in describe("cart") > it("adds an item")
        items.map(x => x) //~ sloc, fn describe("cart") > it("adds an item") > {closure}#1, in describe("cart") > it("adds an item") > {closure}#1
    }) //~ sloc, in describe("cart") > it("adds an item")
    it("adds an item", async () => {}) //~ sloc, fn describe("cart") > it("adds an item")#2, in describe("cart") > it("adds an item")#2
    function helper() {} //~ sloc, fn describe("cart") > helper, in describe("cart") > helper
    it(`holds ${count}`, function () {}) //~ sloc, fn describe("cart") > it(`holds ${count}`), in describe("cart") > it(`holds ${count}`)
}) //~ sloc, in describe("cart")
app.route(1, "/items", () => {}) //~ sloc, fn app.route("/items"), in app.route("/items")

function spread( //~ sloc, fn spread, in spread
    first, // the signature counts //~ sloc, comment, in spread
) { //~ sloc, in spread
    first(() => { //~ sloc, in spread
        function inside() { if (a) {} } //~ sloc, fn spread.inside, in spread.inside, cc +1, cog +1
    }) //~ sloc, in spread
} //~ sloc, in spread

// A name leaves out the arguments of every earlier call, which are other code. //~ comment
select("g").on("over", () => { //~ sloc, fn select().on("over"), in select().on("over")
    first(1) //~ sloc, in select().on("over")
}).on("out", () => { //~ sloc, fn select().on().on("out"), in select().on("over")
    second(2) //~ sloc, in select().on().on("out")
}) //~ sloc, in select().on().on("out")
test.each([[1, 2]])("adds", () => {}) //~ sloc, fn test.each()("adds"), in test.each()("adds")
test.each`table ${1}`("removes", () => {}) //~ sloc, fn test.each()("removes"), in test.each()("removes")
new Shop(1).on("sale", () => {}) //~ sloc, fn new Shop().on("sale"), in new Shop().on("sale")

// It also leaves out comments, the bodies of functions and how it is split over lines. //~ comment
select("g") //~ sloc
    // Draw the axis. //~ comment
    .on("comment", () => {}); //~ sloc, fn select().on("comment"), in select().on("comment")
select("g") //~ sloc
    .on("split", () => {}); //~ sloc, fn select().on("split"), in select().on("split")
( //~ sloc
    await later() //~ sloc
).on("parentheses", () => {}); //~ sloc, fn (await later()).on("parentheses"), in (await later()).on("parentheses")
new /* open */ Shop (1).on("word", () => {}); //~ sloc, comment, fn new Shop().on("word"), in new Shop().on("word")
(function () { //~ sloc, fn {closure}#4, in {closure}#4
    return first(1) //~ sloc, in {closure}#4
})().on("body", () => { //~ sloc, fn (function () {})().on("body"), in {closure}#4
}); //~ sloc, in (function () {})().on("body")
(() => first(1))() //~ sloc, fn {closure}#5, in {closure}#5
    .on("arrow", () => {}); //~ sloc, fn (() => {})().on("arrow"), in (() => {})().on("arrow")
({ open() { return 1 } }) //~ sloc, fn open, in open
    .open().on("method", () => {}); //~ sloc, fn ({ open() {} }).open().on("method"), in ({ open() {} }).open().on("method")
