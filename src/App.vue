<script setup lang="ts">
import { onMounted, ref } from "vue";
import GroupSidebar from "./components/GroupSidebar.vue";
import GameGrid from "./components/GameGrid.vue";
import GroupDialog from "./components/GroupDialog.vue";
import GameDialog from "./components/GameDialog.vue";
import { useLibrary } from "./stores/library";
import type { Game, Group } from "./types";

const library = useLibrary();

// `undefined` = closed, `null` = adding, otherwise editing that item.
const groupDialog = ref<Group | null | undefined>(undefined);
const gameDialog = ref<Game | null | undefined>(undefined);

onMounted(() => library.init());
</script>

<template>
  <div class="app">
    <GroupSidebar @add="groupDialog = null" @edit="groupDialog = $event" />
    <div class="content">
      <div v-if="library.error" class="banner error">
        <span>{{ library.error }}</span>
        <button @click="library.error = null">Dismiss</button>
      </div>
      <div v-if="library.runningGame" class="banner info">
        Playing {{ library.runningGame.name }}…
      </div>
      <GameGrid @add="gameDialog = null" @edit="gameDialog = $event" />
    </div>
  </div>

  <GroupDialog
    v-if="groupDialog !== undefined"
    :group="groupDialog"
    @close="groupDialog = undefined"
  />
  <GameDialog
    v-if="gameDialog !== undefined && library.selectedGroupId != null"
    :game="gameDialog"
    :group-id="library.selectedGroupId"
    @close="gameDialog = undefined"
  />
</template>

<style>
:root {
  --bg: #12161c;
  --panel: #191e26;
  --border: #2a313c;
  --hover: #222935;
  --selected: #2a3446;
  --text: #e6e9ef;
  --muted: #8b95a5;
  --accent: #e0a63a;
  --danger: #e05555;
  --ok: #4fbf7a;
  color-scheme: dark;
  font-family: system-ui, -apple-system, "Segoe UI", sans-serif;
  font-size: 15px;
  color: var(--text);
  background: var(--bg);
}
* {
  box-sizing: border-box;
}
body {
  margin: 0;
  user-select: none;
}
button,
input,
select {
  font: inherit;
  color: inherit;
}
button {
  padding: 6px 14px;
  border-radius: 6px;
  border: 1px solid var(--border);
  background: var(--hover);
  cursor: pointer;
}
button:hover {
  filter: brightness(1.15);
}
button:disabled {
  opacity: 0.5;
  cursor: default;
}
button.primary {
  background: var(--accent);
  border-color: var(--accent);
  color: #1b1405;
  font-weight: 600;
}
button.danger {
  color: var(--danger);
  border-color: color-mix(in srgb, var(--danger) 50%, transparent);
  background: transparent;
}
input,
select {
  width: 100%;
  padding: 7px 10px;
  border-radius: 6px;
  border: 1px solid var(--border);
  background: var(--bg);
  user-select: text;
}
input:focus,
select:focus {
  outline: 2px solid var(--accent);
  outline-offset: -1px;
}
label {
  display: flex;
  flex-direction: column;
  gap: 5px;
  margin-bottom: 14px;
  font-size: 0.9rem;
  color: var(--muted);
}
label input,
label select {
  color: var(--text);
}
code,
.mono {
  font-family: ui-monospace, "JetBrains Mono", monospace;
  font-size: 0.85em;
}
.row {
  display: flex;
  gap: 8px;
}
.row button {
  flex: none;
}
.hint {
  margin: -6px 0 14px;
  font-size: 0.8rem;
  color: var(--muted);
  line-height: 1.5;
}
.form-error {
  color: var(--danger);
  margin: 0 0 12px;
}
.actions {
  display: flex;
  gap: 8px;
  margin-top: 6px;
}
.spacer {
  flex: 1;
}
.app {
  display: grid;
  grid-template-columns: 230px 1fr;
  height: 100vh;
}
.content {
  display: flex;
  flex-direction: column;
  min-height: 0;
}
.content > .main {
  flex: 1;
}
.banner {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 8px 24px;
  font-size: 0.9rem;
}
.banner span {
  flex: 1;
}
.banner.error {
  background: color-mix(in srgb, var(--danger) 20%, var(--panel));
}
.banner.info {
  background: color-mix(in srgb, var(--ok) 18%, var(--panel));
}
</style>
