<script setup lang="ts">
import { computed, ref } from "vue";
import type { Field, ParamValue } from "../examples";

defineProps<{ field: Field }>();
const value = defineModel<ParamValue>();

// Typed views of the model so each input binds to the type it produces.
const text = computed({ get: () => String(value.value ?? ""), set: (v: string) => (value.value = v) });
const number = computed({
  get: () => Number(value.value),
  // A cleared number input yields "", which the Rust side can't parse; keep the last value.
  set: (v: number) => {
    if (typeof v === "number" && Number.isFinite(v)) value.value = v;
  },
});
const checked = computed({ get: () => Boolean(value.value), set: (v: boolean) => (value.value = v) });

const fileInput = ref<HTMLInputElement>();

async function onFile(event: Event) {
  const file = (event.target as HTMLInputElement).files?.[0];
  value.value = file ? new Uint8Array(await file.arrayBuffer()) : undefined;
}

function clearFile() {
  if (fileInput.value) fileInput.value.value = "";
  value.value = undefined;
}
</script>

<template>
  <label v-if="field.type === 'checkbox'" class="field checkbox">
    <input v-model="checked" type="checkbox" />
    <span class="label">{{ field.label }}</span>
  </label>

  <div v-else-if="field.type === 'file'" class="field">
    <span class="label">{{ field.label }}</span>
    <div class="file-row">
      <input ref="fileInput" type="file" :accept="field.accept" :aria-label="field.label" @change="onFile" />
      <button v-if="value" type="button" @click="clearFile">Clear</button>
    </div>
    <small>{{ field.hint }}</small>
  </div>

  <label v-else class="field" :class="field.type">
    <span class="label">
      {{ field.label }}
      <output v-if="field.type === 'range'">{{ number }}</output>
    </span>
    <textarea v-if="field.type === 'textarea'" v-model="text" :rows="field.rows ?? 4" spellcheck="false" />
    <select v-else-if="field.type === 'select'" v-model="text">
      <option v-for="option in field.options" :key="option.value" :value="option.value">{{ option.label }}</option>
    </select>
    <input
      v-else-if="field.type === 'number' || field.type === 'range'"
      v-model.number="number"
      :type="field.type"
      :min="field.min"
      :max="field.max"
      :step="field.step"
    />
    <input v-else v-model="text" :type="field.type" />
  </label>
</template>

<style scoped>
.field {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.label {
  font: 500 0.72rem var(--mono);
  text-transform: uppercase;
  letter-spacing: 0.08em;
  color: var(--ink-soft);
}

output {
  float: right;
  color: var(--ink);
}

.checkbox {
  flex-direction: row;
  align-items: center;
  gap: 10px;
}

input[type="text"],
input[type="number"],
textarea,
select {
  width: 100%;
  font: 400 0.95rem var(--ui);
  color: var(--ink);
  background: var(--sheet);
  border: 1px solid var(--rule);
  border-bottom: 2px solid var(--ink);
  border-radius: 0;
  padding: 8px 10px;
}

textarea {
  font: 400 0.82rem/1.45 var(--mono);
  resize: vertical;
}

input[type="checkbox"],
input[type="range"] {
  accent-color: var(--accent);
}

input[type="checkbox"] {
  width: 18px;
  height: 18px;
  margin: 0;
}

input[type="range"] {
  width: 100%;
}

input[type="color"] {
  width: 100%;
  height: 36px;
  padding: 2px;
  background: var(--sheet);
  border: 1px solid var(--rule);
  cursor: pointer;
}

.file-row {
  display: flex;
  gap: 8px;
  align-items: center;
}

.file-row input {
  flex: 1;
  min-width: 0;
  font: 400 0.85rem var(--ui);
}

small {
  color: var(--ink-soft);
}
</style>
