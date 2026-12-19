/** Shape of a group's boxart. */
export type Orientation = "portrait" | "landscape";

export interface Group {
  id: number;
  name: string;
  commandTemplate: string;
  imagePath: string | null;
  boxartOrientation: Orientation;
  sortOrder: number;
  createdAt: string;
}

export interface Game {
  id: number;
  groupId: number;
  name: string;
  romPath: string;
  boxartPath: string | null;
  cartImagePath: string | null;
  manualPdfPath: string | null;
  lastPlayed: string | null;
  playCount: number;
  createdAt: string;
}

/** Payload of the `game-exited` event. */
export interface GameExited {
  gameId: number;
  success: boolean;
  code: number | null;
}

/** What to do with one media field (image or manual) when saving. */
export type MediaInput =
  | { action: "keep" }
  | { action: "clear" }
  | { action: "set"; path: string };

export interface GameMedia {
  boxart: MediaInput;
  cart: MediaInput;
  manual: MediaInput;
}

/** Payload of the `gamepad` event. */
export type GamepadAction =
  | "up" | "down" | "left" | "right"
  | "play" | "back" | "manual" | "prevGroup" | "nextGroup";
