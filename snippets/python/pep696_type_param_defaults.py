class Ctx[T = int, *Ts = *tuple[int, ...], **P = [str]]:
    pass

def f[T = str](x: T) -> T:
    return x
