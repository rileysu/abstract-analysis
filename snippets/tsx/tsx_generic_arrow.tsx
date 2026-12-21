const id = <T,>(x: T) => x;
const id2 = <T extends unknown>(x: T) => x;
function List<T>({ xs }: { xs: T[] }) { return <div>{xs.length}</div>; }
const el = <List<string> xs={["a"]} />;
