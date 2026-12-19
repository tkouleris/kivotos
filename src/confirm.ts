import { ask } from "@tauri-apps/plugin-dialog";
import { useLibrary } from "./stores/library";
import type { Game, Group } from "./types";

/** Ask, then delete. Returns true if the group was deleted. */
export async function confirmDeleteGroup(group: Group): Promise<boolean> {
  const ok = await ask(
    `Delete "${group.name}" and all of its games? ROM files on disk are not touched.`,
    { title: "Delete group", kind: "warning", okLabel: "Delete", cancelLabel: "Cancel" },
  );
  if (ok) await useLibrary().deleteGroup(group.id);
  return ok;
}

/** Ask, then remove. Returns true if the game was removed. */
export async function confirmDeleteGame(game: Game): Promise<boolean> {
  const ok = await ask(
    `Remove "${game.name}" from the library? The ROM file on disk is not touched.`,
    { title: "Remove game", kind: "warning", okLabel: "Remove", cancelLabel: "Cancel" },
  );
  if (ok) await useLibrary().deleteGame(game.id);
  return ok;
}
