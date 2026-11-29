<script setup lang="ts">
defineProps<{ url?: string; error?: string }>();

// Mobile browsers report false and render nothing inside an iframe.
const inlineViewer = navigator.pdfViewerEnabled !== false;
</script>

<template>
  <div class="proof">
    <span v-for="corner in ['tl', 'tr', 'bl', 'br']" :key="corner" class="crop" :class="corner" />
    <iframe v-if="inlineViewer && url" :src="`${url}#view=FitH`" title="Generated PDF" />
    <div v-else-if="!inlineViewer" class="no-viewer">
      <p>Your browser can't show PDFs inline.</p>
      <a class="button primary" :href="url" target="_blank" rel="noopener">Open the PDF</a>
    </div>
    <pre v-if="error" class="error">{{ error }}</pre>
  </div>
</template>

<style scoped>
.proof {
  position: relative;
  flex: 1;
  min-height: 70vh;
  margin: 14px;
  background: var(--sheet);
  box-shadow: var(--shadow);
}

iframe {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  border: 0;
}

/* Printer's crop marks just outside each corner of the sheet. */
.crop {
  position: absolute;
  width: 14px;
  height: 14px;
  pointer-events: none;
  --mark: 1px solid var(--ink);
}
.tl { top: -14px; left: -14px; border-right: var(--mark); border-bottom: var(--mark); }
.tr { top: -14px; right: -14px; border-left: var(--mark); border-bottom: var(--mark); }
.bl { bottom: -14px; left: -14px; border-right: var(--mark); border-top: var(--mark); }
.br { bottom: -14px; right: -14px; border-left: var(--mark); border-top: var(--mark); }

.no-viewer {
  position: absolute;
  inset: 0;
  display: grid;
  place-content: center;
  justify-items: center;
  gap: 12px;
  padding: 16px;
  text-align: center;
  font: italic 1.1rem var(--display);
}

.error {
  position: absolute;
  left: 16px;
  right: 16px;
  bottom: 16px;
  margin: 0;
  padding: 12px 14px;
  font: 400 0.82rem/1.45 var(--mono);
  white-space: pre-wrap;
  color: var(--accent-ink);
  background: var(--accent);
  box-shadow: var(--shadow);
}

@media (max-width: 820px) {
  .proof {
    min-height: 60vh;
  }
}
</style>
