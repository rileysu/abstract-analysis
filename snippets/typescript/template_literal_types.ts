type Ev<T extends string> = `on${Capitalize<T>}`;
type Getters<T> = { [K in keyof T as `get${Capitalize<string & K>}`]: () => T[K] };
