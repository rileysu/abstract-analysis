async fn run<F: AsyncFn(i32) -> i32>(f: F) -> i32 { f(1).await }
fn main() {
    let c = async |x: i32| x + 1;
    let d = async move |x: i32| -> i32 { x * 2 };
    let _ = run(c);
    let _ = d;
}
