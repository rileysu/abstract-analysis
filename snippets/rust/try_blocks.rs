#![feature(try_blocks)]
fn f() -> Option<i32> { let r: Option<i32> = try { 1? + 2? }; r }
