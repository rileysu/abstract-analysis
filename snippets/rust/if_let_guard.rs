fn f(o: Option<Option<i32>>) -> i32 {
    match o { Some(x) if let Some(y) = x => y, _ => 0 }
}
