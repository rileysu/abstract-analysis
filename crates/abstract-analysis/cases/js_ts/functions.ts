export function parse(a: string): number; //~ sloc
export function parse(a: number): number; //~ sloc
export function parse(a: any): number { return 1 } //~ sloc, fn parse, in parse
declare function external(): void //~ sloc
interface Shape { area(): number } //~ sloc
type Handler = () => void //~ sloc

abstract class Base<T> { //~ sloc
    abstract run(): void //~ sloc
    add(a: string): void //~ sloc
    add(a: any) {} //~ sloc, fn Base.add, in Base.add
    private handle: Handler = () => {} //~ sloc, fn Base.handle, in Base.handle
    @log //~ sloc
    public started(): void {} //~ sloc, fn Base.started, in Base.started
} //~ sloc
namespace Tools.Text { //~ sloc
    export function trim() {} //~ sloc, fn Tools.Text.trim, in Tools.Text.trim
} //~ sloc
declare module "pkg" { //~ sloc
    function declared(): void //~ sloc
} //~ sloc

const typed = (() => 0) as Handler //~ sloc, fn typed, in typed
const checked = (() => 0) satisfies Handler //~ sloc, fn checked, in checked
const sure = (() => 0)! //~ sloc, fn sure, in sure
const asserted = <Handler>(() => 0) //~ sloc, fn asserted, in asserted
export = function () {} //~ sloc, fn default, in default

cart! //~ sloc
    .on("split", () => {}) //~ sloc, fn cart!.on("split"), in cart!.on("split")
