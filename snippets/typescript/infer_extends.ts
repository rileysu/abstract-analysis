type First<T> = T extends [infer H extends string, ...unknown[]] ? H : never;
type Num<T> = T extends `${infer N extends number}` ? N : never;
