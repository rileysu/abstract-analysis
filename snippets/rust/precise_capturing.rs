fn capture<'a, T>(x: &'a T) -> impl Sized + use<'a, T> { x }
fn none() -> impl Fn() + use<> { || {} }
trait Tr { fn m(&self) -> impl Sized + use<Self>; }
