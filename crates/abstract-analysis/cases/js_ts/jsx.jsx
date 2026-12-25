export default function List({ items }) { //~ sloc, fn List, in List
    return ( //~ sloc, in List
        <ul title="// no comment"> //~ sloc, in List
            {/* a comment in braces */} //~ sloc, comment, in List
            {items && <li />} //~ sloc, in List, cc +1, cog +1
            {items.map(i => <li key={i}>{i ? "a" : "b"}</li>)} //~ sloc, in List, cc +1, cog +2
            // text of the element //~ sloc, in List
        </ul> //~ sloc, in List
    ) //~ sloc, in List
} //~ sloc, in List
