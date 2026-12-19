<script setup lang="ts">
import { onBeforeUnmount, onMounted } from "vue";

export interface MenuItem {
  label: string;
  danger?: boolean;
  action: () => void;
}

const props = defineProps<{ x: number; y: number; items: MenuItem[] }>();
const emit = defineEmits<{ close: [] }>();

function choose(item: MenuItem) {
  emit("close");
  item.action();
}

const close = () => emit("close");
const onKey = (e: KeyboardEvent) => e.key === "Escape" && close();

onMounted(() => {
  // Defer, so the opening right-click doesn't close the menu right away.
  setTimeout(() => {
    window.addEventListener("mousedown", close);
    window.addEventListener("contextmenu", close);
  });
  window.addEventListener("keydown", onKey);
  window.addEventListener("blur", close);
});
onBeforeUnmount(() => {
  window.removeEventListener("mousedown", close);
  window.removeEventListener("contextmenu", close);
  window.removeEventListener("keydown", onKey);
  window.removeEventListener("blur", close);
});

// Keep the menu inside the window.
const left = Math.min(props.x, window.innerWidth - 180);
const top = Math.min(props.y, window.innerHeight - props.items.length * 34 - 12);
</script>

<template>
  <ul class="menu" :style="{ left: left + 'px', top: top + 'px' }" @mousedown.stop>
    <li v-for="item in items" :key="item.label">
      <button :class="{ danger: item.danger }" @click="choose(item)">{{ item.label }}</button>
    </li>
  </ul>
</template>

<style scoped>
.menu {
  position: fixed;
  z-index: 20;
  min-width: 170px;
  margin: 0;
  padding: 5px;
  list-style: none;
  background: var(--panel);
  border: 1px solid var(--border);
  border-radius: 8px;
  box-shadow: 0 10px 30px rgb(0 0 0 / 0.5);
}
button {
  width: 100%;
  text-align: left;
  border: none;
  background: transparent;
  padding: 6px 10px;
}
button:hover {
  background: var(--hover);
  filter: none;
}
button.danger {
  color: var(--danger);
}
</style>
