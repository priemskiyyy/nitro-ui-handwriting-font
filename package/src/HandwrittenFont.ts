import type { FontAsset } from "nitro-ui-renderer";

import type { FontTimings } from "./FontTimings";

/** A font made from a photo of the template, registered with NitroUI. */
export type HandwrittenFont = {
  /** What `Text`'s `font` prop takes to show text in it. Each font made has a name of its own. */
  asset: FontAsset;
  byteCount: number;
  /** How many characters it has a glyph for. */
  glyphCount: number;
  /** The characters whose boxes were empty, which the font has no glyph for. */
  missingCharacters: string;
  timings: FontTimings;
};
