interface Producer<out T> { get(): T; }
interface Consumer<in T> { set(v: T): void; }
interface Both<in out T> { f(v: T): T; }
