<script setup lang="ts">
import { computed } from "vue";
import hljs from "highlight.js/lib/core";
import rust from "highlight.js/lib/languages/rust";

hljs.registerLanguage("rust", rust);

const props = defineProps<{ code: string }>();
// highlight.js escapes the source, so the result is safe for v-html.
const highlighted = computed(() => hljs.highlight(props.code, { language: "rust" }).value);
</script>

<template>
  <pre class="source"><code class="hljs" v-html="highlighted" /></pre>
</template>

<style scoped>
.source {
  margin: 0;
  max-height: 78vh;
  overflow: auto;
  padding: 20px 22px;
  background: var(--code-bg);
  color: var(--code-ink);
  font: 400 0.82rem/1.6 var(--mono);
  box-shadow: var(--shadow);
}

.source :deep(.hljs-keyword),
.source :deep(.hljs-built_in) { color: #f08b6e; }
.source :deep(.hljs-string) { color: #b9d48a; }
.source :deep(.hljs-number),
.source :deep(.hljs-literal) { color: #e7c46c; }
.source :deep(.hljs-comment) { color: #8a8375; font-style: italic; }
.source :deep(.hljs-title) { color: #8fc1e3; }
.source :deep(.hljs-type),
.source :deep(.hljs-title.class_) { color: #e8b4d8; }
.source :deep(.hljs-meta),
.source :deep(.hljs-attr) { color: #a8a094; }
.source :deep(.hljs-punctuation) { color: #cfc8b8; }
</style>
