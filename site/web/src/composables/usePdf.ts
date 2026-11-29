import { onScopeDispose, ref, watch, type Ref } from "vue";
import { generate } from "../pkg/tux_pdf_showcase.js";
import type { Params } from "../examples";

export type PdfStatus = "busy" | "ok" | "error";

const DEBOUNCE_MS = 250;

/**
 * Builds the PDF for `exampleId` right away, then again whenever `params` change. Rebuilds are
 * debounced so typing stays responsive.
 */
export function usePdf(exampleId: string, params: Ref<Params>) {
  const url = ref<string>();
  const status = ref<PdfStatus>("busy");
  const error = ref<string>();
  const elapsedMs = ref(0);
  const sizeBytes = ref(0);

  let timer: number | undefined;

  function setUrl(next: string | undefined) {
    if (url.value) URL.revokeObjectURL(url.value);
    url.value = next;
  }

  function build() {
    const start = performance.now();
    try {
      const bytes = generate(exampleId, params.value);
      elapsedMs.value = performance.now() - start;
      sizeBytes.value = bytes.byteLength;
      setUrl(URL.createObjectURL(new Blob([bytes as BlobPart], { type: "application/pdf" })));
      error.value = undefined;
      status.value = "ok";
    } catch (err) {
      error.value = err instanceof Error ? err.message : String(err);
      status.value = "error";
    }
  }

  function schedule(delay: number) {
    window.clearTimeout(timer);
    status.value = "busy";
    timer = window.setTimeout(build, delay);
  }

  build();
  watch(params, () => schedule(DEBOUNCE_MS), { deep: true });

  onScopeDispose(() => {
    window.clearTimeout(timer);
    setUrl(undefined);
  });

  return { url, status, error, elapsedMs, sizeBytes };
}
