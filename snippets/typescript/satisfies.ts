type Colors = Record<string, [number, number, number] | string>;
const palette = { red: [255, 0, 0], green: "#00ff00" } satisfies Colors;
const n = (palette.red satisfies number[]).length;
