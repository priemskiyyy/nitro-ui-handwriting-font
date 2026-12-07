import type { FontAsset } from "nitro-ui-renderer";
import { Fonts } from "nitro-ui-renderer/hybrids";

let registeredCount = 0;

/**
 * Registers a font with NitroUI under a name of its own, and returns the name as `Text` takes it. `Text` loads a font
 * again only when the name changes, so each font made gets a new one; NitroUI can't unregister a font, so the earlier
 * ones stay, some 23 KB each.
 */
export const registerFont = (data: ArrayBuffer): FontAsset => {
  registeredCount += 1;
  const name = `HandwrittenFont-${registeredCount.toString()}`;
  Fonts.registerFont(name, data);
  // eslint-disable-next-line @typescript-eslint/no-unsafe-type-assertion -- NitroUI brands a font's name as a FontAsset only when a font file is imported, and has no public way to name a font registered while the app runs.
  return name as FontAsset;
};
