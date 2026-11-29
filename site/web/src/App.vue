<script setup lang="ts">
import { computed } from "vue";
import { examples } from "./examples";
import { useHashRoute } from "./composables/useHashRoute";
import SiteHeader from "./components/SiteHeader.vue";
import ExampleTabs from "./components/ExampleTabs.vue";
import ExampleWorkspace from "./components/ExampleWorkspace.vue";

const hash = useHashRoute();
const current = computed(() => examples.find((example) => example.id === hash.value) ?? examples[0]);
</script>

<template>
  <SiteHeader />
  <ExampleTabs :examples="examples" :current="current.id" />
  <!-- Keyed so each example starts with fresh params and its own generator. -->
  <ExampleWorkspace :key="current.id" :example="current" />
  <footer class="colophon">
    Built with <code>wasm-bindgen</code> and Vue. Fonts embedded in the PDFs: Roboto. Every document is generated
    locally; nothing is uploaded.
  </footer>
</template>

<style scoped>
.colophon {
  margin-top: auto;
  padding: 18px var(--gutter) 28px;
  border-top: 1px solid var(--rule);
  font-size: 0.85rem;
  color: var(--ink-soft);
}

.colophon code {
  font: 0.8rem var(--mono);
}
</style>
