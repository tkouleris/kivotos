import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Game, GameMedia, Group, MediaInput, Orientation } from "./types";

export const api = {
  listGroups: () => invoke<Group[]>("list_groups"),
  createGroup: (
    name: string, commandTemplate: string, boxartOrientation: Orientation, image: MediaInput,
  ) => invoke<Group>("create_group", { name, commandTemplate, boxartOrientation, image }),
  updateGroup: (
    id: number, name: string, commandTemplate: string, boxartOrientation: Orientation,
    image: MediaInput,
  ) => invoke<Group>("update_group", { id, name, commandTemplate, boxartOrientation, image }),
  deleteGroup: (id: number) => invoke<void>("delete_group", { id }),
  reorderGroups: (ids: number[]) => invoke<void>("reorder_groups", { ids }),

  listGames: (groupId: number) => invoke<Game[]>("list_games", { groupId }),
  searchGames: (query: string) => invoke<Game[]>("search_games", { query }),
  createGame: (groupId: number, name: string, romPath: string, media: GameMedia) =>
    invoke<Game>("create_game", { groupId, name, romPath, media }),
  updateGame: (id: number, groupId: number, name: string, romPath: string, media: GameMedia) =>
    invoke<Game>("update_game", { id, groupId, name, romPath, media }),
  deleteGame: (id: number) => invoke<void>("delete_game", { id }),

  openManual: (id: number) => invoke<void>("open_manual", { id }),
  gamepadCount: () => invoke<number>("gamepad_count"),
  launchGame: (id: number) => invoke<void>("launch_game", { id }),
  nameFromFilename: (path: string) => invoke<string>("name_from_filename", { path }),
};

/** Commands reject with the backend's message string. */
export function errorMessage(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}

/** URL for a file in the media folder (served by the asset protocol). */
export function mediaUrl(path: string | null): string | null {
  return path ? convertFileSrc(path) : null;
}

/** "2 days ago" for a SQLite UTC timestamp ("YYYY-MM-DD HH:MM:SS"). */
export function timeAgo(sqlite: string | null): string {
  if (!sqlite) return "Never";
  const then = new Date(sqlite.replace(" ", "T") + "Z").getTime();
  const secs = Math.round((then - Date.now()) / 1000);
  const rtf = new Intl.RelativeTimeFormat(undefined, { numeric: "auto" });
  const units: [Intl.RelativeTimeFormatUnit, number][] = [
    ["year", 31536000], ["month", 2592000], ["week", 604800],
    ["day", 86400], ["hour", 3600], ["minute", 60],
  ];
  for (const [unit, size] of units) {
    if (Math.abs(secs) >= size) return rtf.format(Math.round(secs / size), unit);
  }
  return "Just now";
}
