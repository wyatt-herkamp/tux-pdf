import source from "../../../wasm/src/examples/hello_world.rs?raw";
import type { Example } from "./types";

export const helloWorld: Example = {
  id: "hello_world",
  title: "Hello World",
  description: "Text in an embedded TrueType font, on the page size of your choice.",
  source,
  fields: [
    { key: "title", label: "Title", type: "text", default: "Hello from WebAssembly!" },
    {
      key: "body",
      label: "Body",
      type: "textarea",
      rows: 4,
      default: [
        "This PDF was generated in your browser by tux-pdf.",
        "Edit the fields on the left and it rebuilds instantly.",
        "Zoë, Ångström, and naïve render with the embedded Roboto font.",
      ].join("\n"),
    },
    { key: "font_size", label: "Font size", type: "range", default: 14, min: 6, max: 36, step: 1 },
    { key: "color", label: "Title color", type: "color", default: "#1e3a8a" },
    {
      key: "page_size",
      label: "Page size",
      type: "select",
      default: "a4",
      options: [
        { value: "a4", label: "A4" },
        { value: "letter", label: "US Letter" },
        { value: "legal", label: "US Legal" },
      ],
    },
    { key: "landscape", label: "Landscape", type: "checkbox", default: false },
  ],
};
