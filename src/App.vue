<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import GroupSidebar from "./components/GroupSidebar.vue";
import TopBar from "./components/TopBar.vue";
import GameGrid from "./components/GameGrid.vue";
import DetailPanel from "./components/DetailPanel.vue";
import GroupDialog from "./components/GroupDialog.vue";
import GameDialog from "./components/GameDialog.vue";
import { confirmDeleteGame } from "./confirm";
import { useLibrary } from "./stores/library";
import type { Game, GamepadAction, Group } from "./types";

const library = useLibrary();
const topBar = ref<InstanceType<typeof TopBar>>();
const gameGrid = ref<InstanceType<typeof GameGrid>>();

// `undefined` = closed, `null` = adding, otherwise editing that item.
const groupDialog = ref<Group | null | undefined>(undefined);
const gameDialog = ref<Game | null | undefined>(undefined);
const dialogOpen = computed(() => groupDialog.value !== undefined || gameDialog.value !== undefined);

/** Move the grid selection by `delta` cards. */
function moveSelection(delta: number) {
  const games = library.visibleGames;
  if (!games.length) return;
  const i = games.findIndex((g) => g.id === library.selectedGameId);
  const next = i < 0 ? 0 : Math.max(0, Math.min(games.length - 1, i + delta));
  library.selectedGameId = games[next].id;
}

function onKeyDown(e: KeyboardEvent) {
  if (dialogOpen.value) return;
  const target = e.target as HTMLElement;
  const inField = target.matches("input, select, textarea");

  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
    e.preventDefault();
    topBar.value?.focusSearch();
    return;
  }

  if (inField) {
    if (target.matches("input[type=search]")) {
      if (e.key === "Escape") {
        library.searchQuery = "";
        target.blur();
      } else if (e.key === "Enter" || e.key === "ArrowDown") {
        // Jump from the search box into the results.
        e.preventDefault();
        target.blur();
        if (library.visibleGames.length) library.selectedGameId = library.visibleGames[0].id;
      }
    }
    return;
  }

  const cols = gameGrid.value?.columns() ?? 1;
  const game = library.selectedGame;
  switch (e.key) {
    case "ArrowLeft": moveSelection(-1); break;
    case "ArrowRight": moveSelection(1); break;
    case "ArrowUp": moveSelection(-cols); break;
    case "ArrowDown": moveSelection(cols); break;
    case "Enter":
      // A focused button handles Enter itself.
      if (!game || target.matches("button")) return;
      library.launch(game.id);
      break;
    case "Delete":
      if (!game) return;
      confirmDeleteGame(game);
      break;
    case "Escape":
      if (!library.searching) return;
      library.searchQuery = "";
      break;
    default:
      return;
  }
  e.preventDefault();
}

function onGamepad(action: GamepadAction) {
  if (dialogOpen.value) {
    if (action === "back") {
      groupDialog.value = undefined;
      gameDialog.value = undefined;
    }
    return;
  }
  const cols = gameGrid.value?.columns() ?? 1;
  const game = library.selectedGame;
  switch (action) {
    case "up": moveSelection(-cols); break;
    case "down": moveSelection(cols); break;
    case "left": moveSelection(-1); break;
    case "right": moveSelection(1); break;
    case "play":
      if (game) library.launch(game.id);
      else moveSelection(0);
      break;
    case "manual":
      if (game?.manualPdfPath) library.openManual(game.id);
      break;
    case "back":
      if (library.searching) library.searchQuery = "";
      (document.activeElement as HTMLElement | null)?.blur();
      break;
    case "prevGroup":
    case "nextGroup":
      library.selectAdjacentGroup(action === "prevGroup" ? -1 : 1).then(() => moveSelection(0));
      break;
  }
}

let unlistenGamepad: UnlistenFn | undefined;

onMounted(async () => {
  window.addEventListener("keydown", onKeyDown);
  unlistenGamepad = await listen<GamepadAction>("gamepad", (ev) => onGamepad(ev.payload));
  await library.init();
});
onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKeyDown);
  unlistenGamepad?.();
});
</script>

<template>
  <div class="app" :style="{ gridTemplateColumns: `${library.sidebarLayout.width}px 1fr` }">
    <GroupSidebar @add="groupDialog = null" @edit="groupDialog = $event" />
    <div class="content">
      <TopBar ref="topBar" />
      <Transition name="banner">
        <div v-if="library.error" class="banner error">
          <span>{{ library.error }}</span>
          <button @click="library.error = null">Dismiss</button>
        </div>
      </Transition>
      <Transition name="banner">
        <div v-if="library.runningGame" class="banner info">
          Playing {{ library.runningGame.name }}…
        </div>
      </Transition>
      <div class="panes">
        <GameGrid ref="gameGrid" @add="gameDialog = null" @edit="gameDialog = $event" />
        <DetailPanel @edit="gameDialog = $event" />
      </div>
    </div>
  </div>

  <Transition name="modal">
    <GroupDialog
      v-if="groupDialog !== undefined"
      :group="groupDialog"
      @close="groupDialog = undefined"
    />
  </Transition>
  <Transition name="modal">
    <GameDialog
      v-if="gameDialog !== undefined && library.selectedGroupId != null"
      :game="gameDialog"
      :group-id="gameDialog?.groupId ?? library.selectedGroupId"
      @close="gameDialog = undefined"
    />
  </Transition>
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
  min-width: 0;
  min-height: 0;
}
.panes {
  flex: 1;
  min-height: 0;
  display: grid;
  grid-template-columns: 1fr 300px;
}
input[type="search"] {
  appearance: none;
}

/* Transitions */
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.14s ease;
}
.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
.modal-enter-active,
.modal-leave-active {
  transition: opacity 0.16s ease;
}
.modal-enter-active .modal,
.modal-leave-active .modal {
  transition: transform 0.16s ease;
}
.modal-enter-from,
.modal-leave-to {
  opacity: 0;
}
.modal-enter-from .modal,
.modal-leave-to .modal {
  transform: scale(0.96) translateY(6px);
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
.banner-enter-active,
.banner-leave-active {
  transition: opacity 0.2s ease;
}
.banner-enter-from,
.banner-leave-to {
  opacity: 0;
}
.banner.info {
  background: color-mix(in srgb, var(--ok) 18%, var(--panel));
}
</style>
