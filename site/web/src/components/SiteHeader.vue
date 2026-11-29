<script setup lang="ts">
const links = [
  { label: "GitHub", href: "https://github.com/wyatt-herkamp/tux-pdf" },
  { label: "crates.io", href: "https://crates.io/crates/tux-pdf" },
  { label: "API docs", href: "./docs/" },
];
</script>

<template>
  <header class="masthead">
    <div>
      <h1>tux&#8209;pdf</h1>
      <p class="tagline">PDFs typeset in Rust, running entirely in your browser via WebAssembly.</p>
    </div>
    <nav class="links">
      <a v-for="link in links" :key="link.href" :href="link.href">{{ link.label }}</a>
    </nav>
  </header>
</template>

<style scoped>
.masthead {
  display: flex;
  justify-content: space-between;
  align-items: flex-end;
  gap: 24px;
  flex-wrap: wrap;
  padding: 36px var(--gutter) 20px;
  border-bottom: 3px double var(--ink);
}

h1 {
  margin: 0;
  font: 800 clamp(3rem, 9vw, 6.5rem) / 0.85 var(--display);
  font-variation-settings: "opsz" 144;
  letter-spacing: -0.04em;
  animation: rise 700ms cubic-bezier(0.2, 0.7, 0.2, 1) both;
}

.tagline {
  margin: 12px 0 0;
  max-width: 34ch;
  font: italic 400 1.15rem/1.35 var(--display);
  color: var(--ink-soft);
  animation: rise 700ms 120ms cubic-bezier(0.2, 0.7, 0.2, 1) both;
}

.links {
  display: flex;
  gap: 4px;
  font: 500 0.8rem var(--mono);
  text-transform: uppercase;
  letter-spacing: 0.08em;
}

.links a {
  text-decoration: none;
  padding: 6px 10px;
  border: 1px solid transparent;
}

.links a:hover {
  border-color: var(--ink);
}
</style>
