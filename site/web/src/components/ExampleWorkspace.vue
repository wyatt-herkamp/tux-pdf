<script setup lang="ts">
import { computed, ref } from "vue";
import { defaultParams, type Example } from "../examples";
import { usePdf } from "../composables/usePdf";
import ParamsForm from "./ParamsForm.vue";
import PdfProof from "./PdfProof.vue";
import SourceCode from "./SourceCode.vue";

const props = defineProps<{ example: Example }>();

const params = ref(defaultParams(props.example));
const { url, status, error, elapsedMs, sizeBytes } = usePdf(props.example.id, params);
const tab = ref<"proof" | "source">("proof");

const statusText = computed(() => {
  if (status.value === "busy") return "Typesetting…";
  if (status.value === "error") return "Failed";
  const size = sizeBytes.value;
  const formatted = size < 1024 * 1024 ? `${(size / 1024).toFixed(1)} KB` : `${(size / 1024 / 1024).toFixed(2)} MB`;
  return `${elapsedMs.value.toFixed(1)} ms · ${formatted}`;
});
</script>

<template>
  <main class="workspace">
    <section aria-label="Parameters">
      <h2>{{ example.title }}</h2>
      <p class="description">{{ example.description }}</p>
      <ParamsForm v-model="params" :fields="example.fields" />
    </section>

    <section class="output">
      <div class="toolbar">
        <div role="tablist" class="tabs">
          <button role="tab" :aria-selected="tab === 'proof'" @click="tab = 'proof'">Proof</button>
          <button role="tab" :aria-selected="tab === 'source'" @click="tab = 'source'">Source</button>
        </div>
        <span class="status" :data-state="status" aria-live="polite">{{ statusText }}</span>
        <a class="button primary" :href="url" :download="`${example.id}.pdf`">Download</a>
      </div>
      <PdfProof v-show="tab === 'proof'" :url="url" :error="error" />
      <SourceCode v-if="tab === 'source'" :code="example.source" />
    </section>
  </main>
</template>

<style scoped>
.workspace {
  display: grid;
  grid-template-columns: minmax(280px, 360px) minmax(0, 1fr);
  gap: clamp(16px, 3vw, 40px);
  padding: 28px var(--gutter);
}

h2 {
  margin: 0;
  font: 600 2rem/1.05 var(--display);
  letter-spacing: -0.02em;
}

.description {
  margin: 8px 0 20px;
  color: var(--ink-soft);
}

.output {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.toolbar {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-bottom: 18px;
}

.tabs {
  display: flex;
  gap: 6px;
}

.tabs button {
  border-color: transparent;
}

.tabs button[aria-selected="true"] {
  border-color: var(--ink);
  background: var(--ink);
  color: var(--paper);
}

.status {
  margin-left: auto;
  font: 400 0.8rem var(--mono);
  color: var(--ink-soft);
  white-space: nowrap;
}

.status::before {
  content: "";
  display: inline-block;
  width: 8px;
  height: 8px;
  margin-right: 8px;
  border-radius: 50%;
  vertical-align: 1px;
  background: var(--ok);
}

.status[data-state="busy"]::before {
  background: var(--accent);
  animation: pulse 700ms infinite alternate;
}

.status[data-state="error"]::before {
  background: var(--accent);
}

@media (max-width: 820px) {
  .workspace {
    grid-template-columns: minmax(0, 1fr);
  }

  .toolbar {
    flex-wrap: wrap;
  }

  .status {
    order: 3;
    width: 100%;
    margin-left: 0;
  }
}
</style>
