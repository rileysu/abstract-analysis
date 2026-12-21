lists = [[1], [2]]
flat = [*xs for xs in lists]
merged = {**d for d in [{"a": 1}]}
s = {*xs for xs in lists}
g = (*xs for xs in lists)
