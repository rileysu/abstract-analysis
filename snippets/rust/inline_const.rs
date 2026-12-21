fn f() -> [Vec<u8>; 4] {
    let v = [const { Vec::new() }; 4];
    v
}
