def first[T](xs: list[T]) -> T:
    return xs[0]

def bounded[T: (int, str), *Ts, **P](x: T, *a: *Ts) -> T:
    return x
