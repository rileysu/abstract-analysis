fn f(x: u32) -> &'static str {
    match x { 0..10 => "low", 10..100 => "mid", _ => "high" }
}
