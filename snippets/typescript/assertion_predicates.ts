function assertStr(v: unknown): asserts v is string {}
function assertDefined(v: unknown): asserts v {}
function isNum(this: void, v: unknown): v is number { return typeof v === "number"; }
const pred = (x: unknown) => typeof x === "string";
