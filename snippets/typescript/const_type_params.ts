function names<const T extends readonly string[]>(xs: T): T { return xs; }
class Holder<const T> { constructor(public v: T) {} }
const f = <const T,>(x: T) => x;
