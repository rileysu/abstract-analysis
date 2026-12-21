class Box[T: int]:
    def get(self) -> T: ...

class Multi[K, V, *Ts, **P](dict[K, V]):
    pass
