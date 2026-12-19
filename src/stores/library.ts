import { defineStore } from "pinia";
import { computed, ref, watch } from "vue";
import { listen } from "@tauri-apps/api/event";
import { api, errorMessage } from "../api";
import type { Game, GameExited, GameMedia, Group, MediaInput } from "../types";

export type SortKey = "name" | "lastPlayed" | "playCount";
/** Sidebar rows: image and name, or a large image only. */
export type SidebarMode = "full" | "image";

const byName = (a: Game, b: Game) =>
  a.name.localeCompare(b.name, undefined, { sensitivity: "base", numeric: true });

const SORTERS: Record<SortKey, (a: Game, b: Game) => number> = {
  name: byName,
  // Most recent first, never-played last.
  lastPlayed: (a, b) => (b.lastPlayed ?? "").localeCompare(a.lastPlayed ?? "") || byName(a, b),
  playCount: (a, b) => b.playCount - a.playCount || byName(a, b),
};

/** A ref kept in localStorage. */
function stored<T>(key: string, fallback: T) {
  let initial = fallback;
  try {
    const raw = localStorage.getItem(key);
    if (raw != null) initial = JSON.parse(raw) as T;
  } catch {
    /* ignore bad values */
  }
  const r = ref<T>(initial);
  watch(r, (v) => localStorage.setItem(key, JSON.stringify(v)));
  return r;
}

export const useLibrary = defineStore("library", () => {
  const groups = ref<Group[]>([]);
  const games = ref<Game[]>([]);
  const selectedGroupId = ref<number | null>(null);
  const selectedGameId = ref<number | null>(null);
  const runningGameId = ref<number | null>(null);
  const error = ref<string | null>(null);
  const gamepadCount = ref(0);

  const searchQuery = ref("");
  const searchResults = ref<Game[]>([]);
  const sortKey = stored<SortKey>("kivotos.sort", "name");
  const cardSize = stored<number>("kivotos.cardSize", 170);
  const sidebarMode = stored<SidebarMode>("kivotos.sidebarMode", "full");
  /** Sidebar image size, 0 (smallest) to 100 (largest). */
  const sidebarSize = stored<number>("kivotos.sidebarSize", 30);

  /** Sidebar width and group image size in px, from the mode and size. */
  const sidebarLayout = computed(() => {
    const t = Math.min(100, Math.max(0, sidebarSize.value)) / 100;
    if (sidebarMode.value === "image") {
      return { width: Math.round(230 + t * 170), image: Math.round(56 + t * 104) };
    }
    const icon = Math.round(32 + t * 64);
    return { width: 198 + icon, image: icon };
  });

  const searching = computed(() => searchQuery.value.trim() !== "");
  const groupById = computed(() => new Map(groups.value.map((g) => [g.id, g])));
  const selectedGroup = computed(() => groupById.value.get(selectedGroupId.value ?? -1) ?? null);

  /** The games shown in the grid: search results or the selected group, sorted. */
  const visibleGames = computed(() =>
    [...(searching.value ? searchResults.value : games.value)].sort(SORTERS[sortKey.value]),
  );
  const selectedGame = computed(
    () => visibleGames.value.find((g) => g.id === selectedGameId.value) ?? null,
  );
  const runningGame = ref<Game | null>(null);

  /** Run an action and show its error, if any, in the banner. */
  async function attempt<T>(fn: () => Promise<T>): Promise<T | undefined> {
    try {
      error.value = null;
      return await fn();
    } catch (e) {
      error.value = errorMessage(e);
      return undefined;
    }
  }

  async function loadGroups() {
    groups.value = await api.listGroups();
    if (!groupById.value.has(selectedGroupId.value ?? -1)) {
      selectedGroupId.value = groups.value[0]?.id ?? null;
    }
    await refreshGames();
  }

  /** Reload the group's games and the search results. */
  async function refreshGames() {
    games.value = selectedGroupId.value == null ? [] : await api.listGames(selectedGroupId.value);
    if (searching.value) searchResults.value = await api.searchGames(searchQuery.value);
    if (!visibleGames.value.some((g) => g.id === selectedGameId.value)) {
      selectedGameId.value = null;
    }
  }

  let searchTimer: ReturnType<typeof setTimeout> | undefined;
  watch(searchQuery, () => {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => attempt(refreshGames), 120);
  });

  async function selectGroup(id: number) {
    searchQuery.value = "";
    searchResults.value = [];
    selectedGroupId.value = id;
    selectedGameId.value = null;
    await attempt(refreshGames);
  }

  /** Select the previous (-1) or next (+1) group, wrapping around. */
  async function selectAdjacentGroup(delta: number) {
    const n = groups.value.length;
    if (!n) return;
    const i = groups.value.findIndex((g) => g.id === selectedGroupId.value);
    const next = groups.value[(((i < 0 ? 0 : i + delta) % n) + n) % n];
    await selectGroup(next.id);
  }

  async function saveGroup(
    id: number | null, name: string, commandTemplate: string, image: MediaInput,
  ) {
    // Let the dialog show validation errors itself.
    const group = id == null
      ? await api.createGroup(name, commandTemplate, image)
      : await api.updateGroup(id, name, commandTemplate, image);
    selectedGroupId.value = group.id;
    await loadGroups();
  }

  async function deleteGroup(id: number) {
    await attempt(async () => {
      await api.deleteGroup(id);
      await loadGroups();
    });
  }

  async function reorderGroups(ids: number[]) {
    const byId = groupById.value;
    groups.value = ids.flatMap((id) => byId.get(id) ?? []);
    await attempt(() => api.reorderGroups(ids));
  }

  async function saveGame(
    id: number | null, groupId: number, name: string, romPath: string, media: GameMedia,
  ) {
    const game = id == null
      ? await api.createGame(groupId, name, romPath, media)
      : await api.updateGame(id, groupId, name, romPath, media);
    await refreshGames();
    if (visibleGames.value.some((g) => g.id === game.id)) selectedGameId.value = game.id;
  }

  async function deleteGame(id: number) {
    await attempt(async () => {
      await api.deleteGame(id);
      await refreshGames();
    });
  }

  async function openManual(id: number) {
    await attempt(() => api.openManual(id));
  }

  async function launch(id: number) {
    if (runningGameId.value != null) return;
    const game = visibleGames.value.find((g) => g.id === id) ?? null;
    await attempt(async () => {
      await api.launchGame(id);
      runningGameId.value = id;
      runningGame.value = game;
    });
  }

  async function onGameExited(e: GameExited) {
    if (runningGameId.value === e.gameId) {
      runningGameId.value = null;
      runningGame.value = null;
    }
    if (!e.success) {
      error.value = e.code == null
        ? "The emulator was terminated by a signal."
        : `The emulator exited with error code ${e.code}.`;
    }
    await refreshGames().catch(() => {});
  }

  async function init() {
    await listen<GameExited>("game-exited", (ev) => onGameExited(ev.payload));
    await listen<number>("gamepad-count", (ev) => (gamepadCount.value = ev.payload));
    gamepadCount.value = await api.gamepadCount().catch(() => 0);
    await attempt(loadGroups);
  }

  return {
    gamepadCount,
    groups, games, selectedGroupId, selectedGameId, runningGameId, runningGame, error,
    searchQuery, sortKey, cardSize, sidebarMode, sidebarSize, sidebarLayout,
    searching, groupById, selectedGroup, visibleGames, selectedGame,
    init, selectGroup, selectAdjacentGroup, saveGroup, deleteGroup, reorderGroups,
    saveGame, deleteGame, openManual, launch,
  };
});
