/// A doc comment is not part of the function //~ comment
#[inline] //~ sloc
pub(crate) fn free<T>( //~ sloc, fn free, in free
    value: T, // the signature counts //~ sloc, comment, in free
) -> T //~ sloc, in free
where //~ sloc, in free
    T: Copy, //~ sloc, in free
{ //~ sloc, in free
    // a comment is no source line //~ comment

    value //~ sloc, in free
} //~ sloc, in free

fn outer() { //~ sloc, fn outer, in outer
    let a = 1; //~ sloc, in outer
    fn nested() { //~ sloc, fn outer::nested, in outer::nested
        fn deeper() {} //~ sloc, fn outer::nested::deeper, in outer::nested::deeper
    } //~ sloc, in outer::nested
    let closure = |x| { //~ sloc, in outer
        move |y| x + y //~ sloc, in outer
    }; //~ sloc, in outer
} //~ sloc, in outer

struct Cart; //~ sloc

impl Cart { //~ sloc
    fn new() -> Self { //~ sloc, fn Cart::new, in Cart::new
        Cart //~ sloc, in Cart::new
    } //~ sloc, in Cart::new
} //~ sloc

impl<T> Stack<T> { //~ sloc
    fn push(&mut self) {} //~ sloc, fn Stack::push, in Stack::push
} //~ sloc

impl Display for &'static shop::Item { //~ sloc
    fn fmt(&self) {} //~ sloc, fn &'static shop::Item::fmt, in &'static shop::Item::fmt
} //~ sloc

trait Priced { //~ sloc
    fn price(&self) -> u32; //~ sloc
    fn free(&self) -> bool { //~ sloc, fn Priced::free, in Priced::free
        false //~ sloc, in Priced::free
    } //~ sloc, in Priced::free
} //~ sloc

extern "C" { //~ sloc
    fn abs(x: i32) -> i32; //~ sloc
} //~ sloc

mod shop { //~ sloc
    mod till { //~ sloc
        fn ring() {} //~ sloc, fn shop::till::ring, in shop::till::ring
    } //~ sloc

    static OPEN: fn() = || {}; //~ sloc, fn shop::{closure}#1, in shop::{closure}#1
} //~ sloc

const NESTED: fn(u8) = |x| { //~ sloc, fn {closure}#1, in {closure}#1
    call(x, |y| { //~ sloc, fn {closure}#2, in {closure}#2
        y //~ sloc, in {closure}#2
    }) //~ sloc, in {closure}#2
}; //~ sloc, in {closure}#1

static HOLDER: fn() = || { //~ sloc, fn {closure}#3, in {closure}#3
    fn helper() {} //~ sloc, fn helper, in helper
}; //~ sloc, in {closure}#3

#[cfg(unix)] //~ sloc
fn twice() {} //~ sloc, fn twice#1, in twice#1
#[cfg(not(unix))] //~ sloc
fn twice() {} //~ sloc, fn twice#2, in twice#2

fn first() { //~ sloc, fn first, in first
} fn second() { //~ sloc, fn second, in first
} //~ sloc, in second

fn around() { fn inside() {} } //~ sloc, fn around, fn around::inside, in around::inside

fn documented_inside() { //~ sloc, fn documented_inside, in documented_inside
    //! An inner doc comment //~ comment
    #![allow(unused)] //~ sloc, in documented_inside
} //~ sloc, in documented_inside
