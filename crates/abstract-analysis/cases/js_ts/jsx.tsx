const Item = <T,>({ value }: { value?: T }) => <li>{value ?? "none"}</li> //~ sloc, fn Item, in Item, cc +1
function chain(a: any, b: any) { //~ sloc, fn chain, in chain
    return a && b as any && b!.c && <p>{a && b!.c() && a}</p>; //~ sloc, in chain, cc +5, cog +2
} //~ sloc, in chain
