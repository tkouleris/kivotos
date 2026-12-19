<script setup lang="ts">
import { mediaUrl } from "../api";
import { useLibrary } from "../stores/library";
import type { Group } from "../types";

const emit = defineEmits<{ add: []; edit: [group: Group] }>();
const library = useLibrary();
</script>

<template>
  <aside class="sidebar">
    <h1 class="brand">Kivotos</h1>
    <nav>
      <button
        v-for="g in library.groups"
        :key="g.id"
        class="group"
        :class="{ active: g.id === library.selectedGroupId }"
        :title="g.commandTemplate + '\n(right-click to edit)'"
        @click="library.selectGroup(g.id)"
        @contextmenu.prevent="emit('edit', g)"
      >
        <img v-if="g.imagePath" class="icon" :src="mediaUrl(g.imagePath)!" alt="" />
        <span v-else class="icon">{{ g.name.slice(0, 2).toUpperCase() }}</span>
        <span class="label">{{ g.name }}</span>
      </button>
    </nav>
    <button class="add" @click="emit('add')">+ Add group</button>
  </aside>
</template>

<style scoped>
.sidebar {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 16px 12px;
  background: var(--panel);
  border-right: 1px solid var(--border);
  overflow-y: auto;
}
.brand {
  font-size: 1.15rem;
  letter-spacing: 0.08em;
  margin: 0 6px 12px;
  color: var(--accent);
}
nav {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.group {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  padding: 7px 8px;
  border: none;
  background: transparent;
  text-align: left;
}
.group:hover {
  background: var(--hover);
}
.group.active {
  background: var(--selected);
}
.icon {
  flex: none;
  width: 32px;
  height: 32px;
  border-radius: 6px;
  display: grid;
  place-items: center;
  font-size: 0.75rem;
  font-weight: 700;
  background: var(--border);
}
img.icon {
  object-fit: contain;
  background: transparent;
}
.label {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.add {
  margin-top: 8px;
  border-style: dashed;
  background: transparent;
}
</style>
