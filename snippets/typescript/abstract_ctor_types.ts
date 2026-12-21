type Ctor<T> = abstract new (...args: any[]) => T;
abstract class Base { abstract m(): void; protected abstract readonly p: number; }
