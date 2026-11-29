export type ParamValue = string | number | boolean | Uint8Array | undefined;

/** Form values, keyed by the field names of the example's Rust `Params` struct. */
export type Params = Record<string, ParamValue>;

interface FieldBase {
  /** Must match a field of the example's Rust `Params` struct. */
  key: string;
  label: string;
}

export interface TextField extends FieldBase {
  type: "text";
  default: string;
}

export interface TextareaField extends FieldBase {
  type: "textarea";
  default: string;
  rows?: number;
}

export interface NumberField extends FieldBase {
  type: "number" | "range";
  default: number;
  min?: number;
  max?: number;
  step?: number;
}

export interface ColorField extends FieldBase {
  type: "color";
  default: string;
}

export interface CheckboxField extends FieldBase {
  type: "checkbox";
  default: boolean;
}

export interface SelectField extends FieldBase {
  type: "select";
  default: string;
  options: { value: string; label: string }[];
}

export interface FileField extends FieldBase {
  type: "file";
  accept: string;
  hint: string;
}

export type Field =
  | TextField
  | TextareaField
  | NumberField
  | ColorField
  | CheckboxField
  | SelectField
  | FileField;

export interface Example {
  /** The name `generate` dispatches on in `site/wasm/src/lib.rs`. */
  id: string;
  title: string;
  description: string;
  /** The Rust source shown in the Source tab. */
  source: string;
  fields: Field[];
}

export function defaultParams(example: Example): Params {
  return Object.fromEntries(
    example.fields.map((field) => [field.key, field.type === "file" ? undefined : field.default]),
  );
}
