import type { FontProgress, HandwrittenFont } from "nitro-ui-handwriting-font";

import type { TileState } from "types/TileState";
import { assertUnreachable } from "utils/assertUnreachable";

/** What the grid shows for the box at `index`, for `character`: a scan under way lights the boxes up as it traces them. */
export const tileState = (
  progress: FontProgress,
  font: HandwrittenFont | undefined,
  character: string,
  index: number
): TileState => {
  if (progress.status === "TRACING") {
    return index < progress.tracedCount ? "TRACED" : "WAITING";
  }
  if (progress.status === "BUILDING") {
    return "TRACED";
  }
  if (progress.status === "FINDING") {
    return "WAITING";
  }
  if (
    progress.status === "IDLE" ||
    progress.status === "READY" ||
    progress.status === "FAILED"
  ) {
    if (font === undefined) {
      return "WAITING";
    }
    return font.missingCharacters.includes(character) ? "MISSING" : "WRITTEN";
  }
  return assertUnreachable(progress);
};
