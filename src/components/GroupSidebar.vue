<script setup lang="ts">
import { computed, ref } from "vue";
import ContextMenu, { type MenuItem } from "./ContextMenu.vue";
import { mediaUrl } from "../api";
import { confirmDeleteGroup } from "../confirm";
import { useLibrary } from "../stores/library";
import type { Group } from "../types";

const emit = defineEmits<{ add: []; edit: [group: Group] }>();
const library = useLibrary();

// ---- Right-click menu ----

const menu = ref<{ x: number; y: number; items: MenuItem[] } | null>(null);

function openMenu(e: MouseEvent, group: Group) {
  menu.value = {
    x: e.clientX,
    y: e.clientY,
    items: [
      { label: "Edit name, image or command…", action: () => emit("edit", group) },
      { label: "Delete group…", danger: true, action: () => confirmDeleteGroup(group) },
    ],
  };
}

// ---- Drag to reorder ----

interface Drag {
  id: number;
  startY: number;
  active: boolean;
  /** Vertical midpoints of the items, measured when the drag starts. */
  mids: number[];
  order: number[];
}

const sidebar = ref<HTMLElement>();
const drag = ref<Drag | null>(null);
let suppressClick = false;

const shown = computed(() =>
  drag.value?.active
    ? drag.value.order.flatMap((id) => library.groupById.get(id) ?? [])
    : library.groups,
);

function onMouseDown(e: MouseEvent, group: Group) {
  if (e.button !== 0) return;
  drag.value = {
    id: group.id,
    startY: e.clientY,
    active: false,
    mids: [],
    order: library.groups.map((g) => g.id),
  };
  window.addEventListener("mousemove", onMouseMove);
  window.addEventListener("mouseup", onMouseUp, { once: true });
}

function onMouseMove(e: MouseEvent) {
  const d = drag.value;
  if (!d) return;
  if (!d.active) {
    if (Math.abs(e.clientY - d.startY) < 5) return;
    d.active = true;
    d.mids = [...(sidebar.value?.querySelectorAll("nav > .group") ?? [])].map((el) => {
      const r = el.getBoundingClientRect();
      return r.top + r.height / 2;
    });
  }
  // Position among the other items = how many original midpoints lie above the cursor.
  const others = library.groups.map((g) => g.id).filter((id) => id !== d.id);
  const idx = d.mids.filter((m, i) => library.groups[i].id !== d.id && m < e.clientY).length;
  others.splice(idx, 0, d.id);
  d.order = others;
}

function onMouseUp() {
  window.removeEventListener("mousemove", onMouseMove);
  const d = drag.value;
  drag.value = null;
  if (!d?.active) return;
  suppressClick = true;
  setTimeout(() => (suppressClick = false));
  const before = library.groups.map((g) => g.id);
  if (d.order.some((id, i) => id !== before[i])) library.reorderGroups(d.order);
}

function onClick(group: Group) {
  if (!suppressClick) library.selectGroup(group.id);
}
</script>

<template>
  <aside ref="sidebar" class="sidebar">
    <h1 class="brand">Kivotos</h1>
    <TransitionGroup
      tag="nav"
      name="list"
      :class="{ dragging: drag?.active, 'image-only': library.sidebarMode === 'image' }"
      :style="{ '--img': library.sidebarLayout.image + 'px' }"
    >
      <button
        v-for="g in shown"
        :key="g.id"
        class="group"
        :class="{
          active: g.id === library.selectedGroupId && !library.searching,
          lifted: drag?.active && drag.id === g.id,
        }"
        :title="`${g.name}\n${g.commandTemplate}`"
        @mousedown="onMouseDown($event, g)"
        @click="onClick(g)"
        @contextmenu.prevent="openMenu($event, g)"
      >
        <template v-if="library.sidebarMode === 'image'">
          <img v-if="g.imagePath" class="banner" :src="mediaUrl(g.imagePath)!" :alt="g.name" draggable="false" />
          <span v-else class="banner text">{{ g.name }}</span>
        </template>
        <template v-else>
          <img v-if="g.imagePath" class="icon" :src="mediaUrl(g.imagePath)!" alt="" draggable="false" />
          <span v-else class="icon">{{ g.name.slice(0, 2).toUpperCase() }}</span>
          <span class="label">{{ g.name }}</span>
        </template>
      </button>
    </TransitionGroup>
    <button class="add" @click="emit('add')">+ Add group</button>
    <p v-if="library.groups.length > 1" class="tip">Drag to reorder · right-click to edit</p>

    <footer class="foot">
      <div class="mode" role="radiogroup" aria-label="Sidebar style">
        <button
          role="radio"
          :aria-checked="library.sidebarMode === 'full'"
          :class="{ on: library.sidebarMode === 'full' }"
          title="Image and name"
          @click="library.sidebarMode = 'full'"
        >
          <svg viewBox="0 0 16 16"><rect x="1" y="3" width="5" height="4" rx="1" /><rect x="8" y="4.5" width="7" height="1.5" rx=".75" /><rect x="1" y="9" width="5" height="4" rx="1" /><rect x="8" y="10.5" width="7" height="1.5" rx=".75" /></svg>
        </button>
        <button
          role="radio"
          :aria-checked="library.sidebarMode === 'image'"
          :class="{ on: library.sidebarMode === 'image' }"
          title="Image only"
          @click="library.sidebarMode = 'image'"
        >
          <svg viewBox="0 0 16 16"><rect x="1" y="2" width="14" height="5" rx="1" /><rect x="1" y="9" width="14" height="5" rx="1" /></svg>
        </button>
      </div>
      <input
        v-model.number="library.sidebarSize"
        type="range"
        min="0"
        max="100"
        step="5"
        title="Image size"
        aria-label="Group image size"
      />
    </footer>

    <ContextMenu v-if="menu" v-bind="menu" @close="menu = null" />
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
.foot {
  position: sticky;
  bottom: -16px;
  margin: auto -12px -16px;
  padding: 10px 12px;
  display: flex;
  align-items: center;
  gap: 10px;
  background: var(--panel);
  border-top: 1px solid var(--border);
}
.foot input[type="range"] {
  flex: 1;
  min-width: 0;
  padding: 0;
  border: none;
  background: transparent;
  accent-color: var(--accent);
}
.foot input[type="range"]:focus {
  outline: none;
}
.mode {
  display: flex;
  padding: 2px;
  border-radius: 6px;
  background: var(--bg);
  border: 1px solid var(--border);
}
.mode button {
  display: grid;
  place-items: center;
  padding: 3px 6px;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: var(--muted);
}
.mode button.on {
  background: var(--selected);
  color: var(--text);
}
.mode svg {
  width: 14px;
  height: 14px;
  fill: currentColor;
}
nav.image-only {
  gap: 6px;
}
nav.image-only .group {
  padding: 6px;
}
.banner {
  width: 100%;
  height: var(--img);
  border-radius: 6px;
}
img.banner {
  object-fit: contain;
}
.banner.text {
  display: grid;
  place-items: center;
  padding: 0 8px;
  background: var(--border);
  font-weight: 700;
  text-align: center;
  overflow: hidden;
  line-height: 1.2;
}
nav {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
nav.dragging {
  cursor: grabbing;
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
  transition: background 0.15s;
}
.group:hover {
  background: var(--hover);
  filter: none;
}
.group.active {
  background: var(--selected);
}
.group.lifted {
  background: var(--selected);
  box-shadow: 0 6px 18px rgb(0 0 0 / 0.45);
  position: relative;
  z-index: 1;
}
.list-move {
  transition: transform 0.18s ease;
}
.icon {
  flex: none;
  width: var(--img);
  height: var(--img);
  border-radius: 6px;
  display: grid;
  place-items: center;
  font-size: calc(var(--img) * 0.36);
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
.tip {
  margin: 4px 6px;
  font-size: 0.75rem;
  color: var(--muted);
}
</style>
