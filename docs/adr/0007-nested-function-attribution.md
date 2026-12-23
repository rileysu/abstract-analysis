# Score named functions alone and unnamed ones with the function around them

Functions can hold other functions, and three metrics divide by a sum over all functions, so each line and each decision must belong to one function only. A named function is scored alone, even inside another function, because a reader can follow it by its name. An unnamed one, such as a closure, lambda or callback, is part of the named function around it, because it is read in place. An unnamed function with no named function around it is scored alone.

In JS/TS, a function or arrow counts as named when it is assigned to a variable, property or field, or exported as default, since that is a common way to declare one. Rust closures and Python lambdas always count as unnamed.

## Considered Options

- Score every function alone, including closures and callbacks. Rejected because moving code into a callback would lower the complexity of the function around it, although a reader still reads it in place.
- Score everything as part of the outermost function. Rejected because a JS test file inside one `describe` callback would be one function. It raised the erosion of excalidraw from 0.592 to 0.757.

## Consequences

- Cognitive Complexity departs from the SonarSource white paper, which scores a nested named function inside its parent. Ours starts again at nesting 0, so the paper's exemptions for Python decorators and JS outer functions are not needed.
- Giving a callback a name moves its lines and complexity out of the function around it.
- A callback outside any named function, such as each `it` in a JS test file, is a function of its own.
