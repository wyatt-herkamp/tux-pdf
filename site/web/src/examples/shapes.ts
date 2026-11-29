import source from "../../../wasm/src/examples/shapes.rs?raw";
import type { Example } from "./types";

export const shapes: Example = {
  id: "shapes",
  title: "Shapes",
  description: "Rectangles, circles, polygons, Bézier paths, clipping, and transparency.",
  source,
  fields: [
    {
      key: "paint_mode",
      label: "Paint mode",
      type: "select",
      default: "fill_stroke",
      options: [
        { value: "fill_stroke", label: "Fill + stroke" },
        { value: "fill", label: "Fill" },
        { value: "stroke", label: "Stroke" },
      ],
    },
    { key: "fill_color", label: "Fill", type: "color", default: "#4089d9" },
    { key: "accent_color", label: "Accent", type: "color", default: "#e67333" },
    { key: "stroke_color", label: "Stroke", type: "color", default: "#1a264d" },
    { key: "stroke_width", label: "Stroke width", type: "range", default: 2, min: 0.5, max: 8, step: 0.5 },
    { key: "dashed", label: "Dashed strokes", type: "checkbox", default: false },
    { key: "opacity", label: "Overlap opacity", type: "range", default: 0.5, min: 0, max: 1, step: 0.05 },
  ],
};
