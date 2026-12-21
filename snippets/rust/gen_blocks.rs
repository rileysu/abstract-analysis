#![feature(gen_blocks)]
fn evens() -> impl Iterator<Item = u32> {
    gen {
        for i in 0..10 {
            if i % 2 == 0 { yield i; }
        }
    }
}
fn moved(v: Vec<u32>) -> impl Iterator<Item = u32> {
    gen move { for x in v { yield x; } }
}
