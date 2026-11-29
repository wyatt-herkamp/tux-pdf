import { onScopeDispose, ref } from "vue";

/** The current `location.hash` without the leading `#`, kept in sync with navigation. */
export function useHashRoute() {
  const hash = ref(location.hash.slice(1));
  const update = () => (hash.value = location.hash.slice(1));
  window.addEventListener("hashchange", update);
  onScopeDispose(() => window.removeEventListener("hashchange", update));
  return hash;
}
