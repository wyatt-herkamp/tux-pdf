<script setup lang="ts">
import type { Example } from "../examples";

defineProps<{ examples: Example[]; current: string }>();
</script>

<template>
  <nav class="plates" aria-label="Examples">
    <a
      v-for="(example, index) in examples"
      :key="example.id"
      :href="`#${example.id}`"
      :aria-current="example.id === current ? 'page' : undefined"
      :style="{ animationDelay: `${200 + index * 60}ms` }"
    >
      <span class="number">{{ String(index + 1).padStart(2, "0") }}</span>
      {{ example.title }}
    </a>
  </nav>
</template>

<style scoped>
.plates {
  display: flex;
  overflow-x: auto;
  border-bottom: 1px solid var(--ink);
  padding: 0 var(--gutter);
  scrollbar-width: none;
}

a {
  flex: none;
  display: flex;
  align-items: baseline;
  gap: 8px;
  padding: 14px 18px 12px;
  text-decoration: none;
  font-weight: 500;
  border-right: 1px solid var(--rule);
  animation: rise 500ms both;
}

a:first-child {
  border-left: 1px solid var(--rule);
}

a:hover {
  background: var(--paper-deep);
}

a[aria-current] {
  background: var(--ink);
  color: var(--paper);
}

.number {
  font: 500 0.75rem var(--mono);
  color: var(--ink-soft);
}

a[aria-current] .number {
  color: var(--accent);
}
</style>
