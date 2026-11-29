<script setup lang="ts">
import type { Field, Params } from "../examples";
import ParamField from "./ParamField.vue";

defineProps<{ fields: Field[] }>();
const params = defineModel<Params>({ required: true });
</script>

<template>
  <form autocomplete="off" @submit.prevent>
    <ParamField v-for="field in fields" :key="field.key" v-model="params[field.key]" :field="field" />
  </form>
</template>

<style scoped>
form {
  display: grid;
  /* Color pickers sit three to a row; every other field spans the full width. */
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 14px 10px;
}

form > :not(.color) {
  grid-column: 1 / -1;
}
</style>
