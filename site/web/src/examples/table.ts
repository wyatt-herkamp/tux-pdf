import source from "../../../wasm/src/examples/table.rs?raw";
import type { Example } from "./types";

function sampleCsv(): string {
  const items = ["Penguin plush", "Kernel mug", "Tux sticker pack", "Terminal hoodie"];
  const rows = ["Order,Customer,Item,Quantity,Total"];
  for (let n = 1; n <= 40; n++) {
    const quantity = (n % 7) + 1;
    rows.push(`#${10_000 + n * 37},Customer ${n},${items[n % items.length]},${quantity},$${quantity * 12}.00`);
  }
  return rows.join("\n") + "\n";
}

export const table: Example = {
  id: "table",
  title: "CSV Table",
  description: "Paste any CSV. Rows flow onto new pages and the header repeats on each one.",
  source,
  fields: [
    { key: "csv", label: "CSV", type: "textarea", rows: 10, default: sampleCsv() },
    { key: "font_size", label: "Font size", type: "range", default: 11, min: 6, max: 20, step: 1 },
    {
      key: "fill_column",
      label: "Column that fills the width (0-based)",
      type: "number",
      default: 2,
      min: 0,
      step: 1,
    },
    { key: "header_color", label: "Header", type: "color", default: "#c7d7f0" },
    { key: "stripe_color", label: "Stripes", type: "color", default: "#e8eef7" },
    { key: "border_color", label: "Borders", type: "color", default: "#1f2937" },
  ],
};
