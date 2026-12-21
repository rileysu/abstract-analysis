import data from "./data.json" with { type: "json" };
export { default as cfg } from "./cfg.json" with { type: "json" };
const m = await import("./x.json", { with: { type: "json" } });
