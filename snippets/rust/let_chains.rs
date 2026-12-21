fn f(a: Option<i32>, b: Option<i32>) -> i32 {
    if let Some(x) = a && let Some(y) = b && x > y {
        return x;
    }
    while let Some(x) = a && x > 0 {
        break;
    }
    0
}
