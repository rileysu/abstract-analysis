match cmd:
    case {"x": int(x), **rest} if x > 0:
        pass
    case [1, *_] | (2, _):
        pass
    case Point(x=0, y=0) as p:
        pass
    case _:
        pass
