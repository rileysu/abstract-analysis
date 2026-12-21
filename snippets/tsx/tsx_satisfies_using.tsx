const cfg = { a: 1 } satisfies Record<string, number>;
function C() { using r = res(); return <div data-x={cfg.a satisfies number}>{r.v}</div>; }
