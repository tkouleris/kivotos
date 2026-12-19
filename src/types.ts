export interface Group {
  id: number;
  name: string;
  commandTemplate: string;
  imagePath: string | null;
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
