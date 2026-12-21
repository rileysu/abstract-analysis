const enum E { A = 1, B = A << 1 }
declare namespace NS { export const v: number; }
declare module "m" { export function f(): void; }
declare global { interface Window { x: number } }
