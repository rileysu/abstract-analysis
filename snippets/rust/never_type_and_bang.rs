#![feature(never_type)]
fn diverge() -> ! { loop {} }
fn f() -> Result<u8, !> { Ok(1) }
