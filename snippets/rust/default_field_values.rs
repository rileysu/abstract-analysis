#![feature(default_field_values)]
struct Cfg { a: u8 = 1, b: bool = true }
fn f() -> Cfg { Cfg { a: 2, .. } }
