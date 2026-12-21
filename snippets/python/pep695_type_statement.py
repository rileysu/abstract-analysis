type Point = tuple[float, float]
type ListOrSet[T] = list[T] | set[T]
type Rec[T] = T | list[Rec[T]]
type = 5
print(type(type))
