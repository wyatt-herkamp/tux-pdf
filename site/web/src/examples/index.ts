import { forms } from "./forms";
import { helloWorld } from "./helloWorld";
import { images } from "./images";
import { shapes } from "./shapes";
import { table } from "./table";
import type { Example } from "./types";

export type { Example, Field, Params, ParamValue } from "./types";
export { defaultParams } from "./types";

export const examples: Example[] = [helloWorld, table, shapes, forms, images];
