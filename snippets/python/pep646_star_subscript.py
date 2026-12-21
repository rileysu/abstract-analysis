from typing import TypeVarTuple
Ts = TypeVarTuple("Ts")
def f(*args: *Ts) -> tuple[int, *Ts]: ...
x: tuple[*tuple[int, ...]]
