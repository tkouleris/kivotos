import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { listen } from "@tauri-apps/api/event";
import { api, errorMessage } from "../api";
import type { Game, GameExited, GameMedia, Group, MediaInput } from "../types";

export const useLibrary = defineStore("library", () => {
  const groups = ref<Group[]>([]);
  const games = ref<Game[]>([]);
  const selectedGroupId = ref<number | null>(null);
  const selectedGameId = ref<number | null>(null);
  const runningGameId = ref<number | null>(null);
  const error = ref<string | null>(null);

  const selectedGroup = computed(
    () => groups.value.find((g) => g.id === selectedGroupId.value) ?? null,
  );
  const runningGame = computed(
    () => games.value.find((g) => g.id === runningGameId.value) ?? null,
  );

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
    if (!groups.value.some((g) => g.id === selectedGroupId.value)) {
      selectedGroupId.value = groups.value[0]?.id ?? null;
    }
    await loadGames();
  }

  async function loadGames() {
    games.value = selectedGroupId.value == null ? [] : await api.listGames(selectedGroupId.value);
    if (!games.value.some((g) => g.id === selectedGameId.value)) {
      selectedGameId.value = null;
    }
  }

  async function selectGroup(id: number) {
    selectedGroupId.value = id;
    selectedGameId.value = null;
    await attempt(loadGames);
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

  async function saveGame(
    id: number | null, groupId: number, name: string, romPath: string, media: GameMedia,
  ) {
    const game = id == null
      ? await api.createGame(groupId, name, romPath, media)
      : await api.updateGame(id, groupId, name, romPath, media);
    await loadGames();
    if (game.groupId === selectedGroupId.value) selectedGameId.value = game.id;
  }

  async function deleteGame(id: number) {
    await attempt(async () => {
      await api.deleteGame(id);
      await loadGames();
    });
  }

  async function openManual(id: number) {
    await attempt(() => api.openManual(id));
  }

  async function launch(id: number) {
    if (runningGameId.value != null) return;
    await attempt(async () => {
      await api.launchGame(id);
      runningGameId.value = id;
    });
  }

  async function onGameExited(e: GameExited) {
    if (runningGameId.value === e.gameId) runningGameId.value = null;
    if (!e.success) {
      error.value = e.code == null
        ? "The emulator was terminated by a signal."
        : `The emulator exited with error code ${e.code}.`;
    }
    await loadGames().catch(() => {});
  }

  async function init() {
    await listen<GameExited>("game-exited", (ev) => onGameExited(ev.payload));
    await attempt(loadGroups);
  }

  return {
    groups, games, selectedGroupId, selectedGameId, runningGameId, error,
    selectedGroup, runningGame,
    init, selectGroup, saveGroup, deleteGroup, saveGame, deleteGame, openManual, launch,
  };
});
