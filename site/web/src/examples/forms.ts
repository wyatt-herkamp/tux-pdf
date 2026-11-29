import source from "../../../wasm/src/examples/forms.rs?raw";
import type { Example } from "./types";

export const forms: Example = {
  id: "forms",
  title: "Interactive Form",
  description: "Fillable text fields, a dropdown, radio buttons, and a checkbox. Open it in a viewer and type.",
  source,
  fields: [
    { key: "form_title", label: "Form title", type: "text", default: "Conference Registration" },
    { key: "name", label: "Name", type: "text", default: "Jane Doe" },
    { key: "email", label: "Email", type: "text", default: "jane@example.com" },
    {
      key: "countries",
      label: "Country options (one per line)",
      type: "textarea",
      rows: 5,
      default: "United States\nCanada\nMexico\nGermany\nJapan",
    },
    { key: "selected_country", label: "Selected country", type: "text", default: "Canada" },
    {
      key: "size",
      label: "T-shirt size",
      type: "select",
      default: "M",
      options: ["S", "M", "L", "XL"].map((size) => ({ value: size, label: size })),
    },
    { key: "newsletter", label: "Newsletter checked", type: "checkbox", default: true },
    { key: "notes", label: "Notes", type: "textarea", rows: 3, default: "Vegetarian lunch, please." },
    { key: "field_color", label: "Field background", type: "color", default: "#eef2ff" },
  ],
};
