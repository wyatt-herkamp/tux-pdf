import source from "../../../wasm/src/examples/images.rs?raw";
import type { Example } from "./types";

export const images: Example = {
  id: "images",
  title: "Images",
  description: "Fit modes, flips, rotation, and opacity. JPEGs are embedded without re-encoding.",
  source,
  fields: [
    {
      key: "image",
      label: "Image",
      type: "file",
      // The wasm crate only enables the png and jpeg decoders.
      accept: "image/png,image/jpeg",
      hint: "PNG or JPEG. Leave empty to use a generated test pattern.",
    },
    { key: "rotation", label: "Rotation (°)", type: "range", default: 15, min: -180, max: 180, step: 5 },
    { key: "opacity", label: "Opacity", type: "range", default: 0.5, min: 0, max: 1, step: 0.05 },
  ],
};
