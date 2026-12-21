#![feature(gen_blocks)]
gen fn count() -> u32 { yield 1; yield 2; }
async gen fn stream() -> u32 { yield 1; }
