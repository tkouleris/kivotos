import { invoke } from "@tauri-apps/api/core";
import type { Game, Group } from "./types";

export const api = {
  listGroups: () => invoke<Group[]>("list_groups"),
  createGroup: (name: string, commandTemplate: string) =>
    invoke<Group>("create_group", { name, commandTemplate }),
  updateGroup: (id: number, name: string, commandTemplate: string) =>
    invoke<Group>("update_group", { id, name, commandTemplate }),
  deleteGroup: (id: number) => invoke<void>("delete_group", { id }),
  reorderGroups: (ids: number[]) => invoke<void>("reorder_groups", { ids }),

  listGames: (groupId: number) => invoke<Game[]>("list_games", { groupId }),
  searchGames: (query: string) => invoke<Game[]>("search_games", { query }),
  createGame: (groupId: number, name: string, romPath: string) =>
    invoke<Game>("create_game", { groupId, name, romPath }),
  updateGame: (id: number, groupId: number, name: string, romPath: string) =>
    invoke<Game>("update_game", { id, groupId, name, romPath }),
  deleteGame: (id: number) => invoke<void>("delete_game", { id }),

  launchGame: (id: number) => invoke<void>("launch_game", { id }),
  nameFromFilename: (path: string) => invoke<string>("name_from_filename", { path }),
};

/** Commands reject with the backend's message string. */
export function errorMessage(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}
