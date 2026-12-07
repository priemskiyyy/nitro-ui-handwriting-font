import type { Image } from "nitro-ui-renderer/hybrids";

import { createValue } from "./createValue";
import type { FontProgress } from "./FontProgress";
import { HandwritingFont, type PhotoSource } from "./HandwritingFont.nitro";
import type { HandwrittenFont } from "./HandwrittenFont";
import type { MutableValue } from "./MutableValue";
import type { ObservableValue } from "./ObservableValue";
import { parseFontFile, parseTracedBox } from "./parseNative";
import { registerFont } from "./registerFont";
import type { Scan, TracedBox } from "./Scan.nitro";

export type FontMakerOptions = {
  /** The family name to export fonts with. */
  family?: string;
};

/**
 * Makes fonts from photos of the template. Its input is a value to set, like Reanimated's shared values, and what
 * comes back are values to read with `useHandwritingValue`, each on its own, so a progress line re-renders as boxes
 * are traced and the text only when a new font is ready. The work runs on a thread of its own, never on JavaScript's.
 */
export type FontMaker = {
  /** The characters the template has a box for, in order: what `TRACING`'s count counts and a font can have. */
  characters: string;
  /**
   * The family name the exported font carries, as Font Book and Pages list it. Setting it costs nothing: the font
   * shown in the app looks the same under any name, so the name is applied when the font is exported.
   */
  family: MutableValue<string>;
  /** Where making the latest font has got to. */
  progress: ObservableValue<FontProgress>;
  /** The latest font made, registered and ready for `Text`, or undefined before the first. It stays while a newer one is made. */
  font: ObservableValue<HandwrittenFont | undefined>;
  /**
   * Shows the camera or the photo library, and makes a font from the photo taken or picked. Nothing changes when the
   * camera or library is closed without one; what goes wrong, such as a phone without a camera, shows in `progress`.
   */
  choosePhoto: (source: PhotoSource) => void;
  /** Makes a font from a photo of the filled-in template got some other way. A newer photo supersedes it. */
  make: (photo: Image) => void;
  /**
   * Builds the latest font again under `family`, which takes a few tens of milliseconds, and opens the share sheet
   * for it, to install it or send it on.
   *
   * @throws If no font has been made yet.
   */
  exportFont: () => Promise<void>;
};

const DEFAULT_FAMILY = "My Handwriting";

const messageOf = (error: unknown) =>
  error instanceof Error ? error.message : "The font couldn't be made.";

/** A font maker with nothing made yet. */
export const createFontMaker = ({
  family: initialFamily = DEFAULT_FAMILY,
}: FontMakerOptions = {}): FontMaker => {
  const characters = HandwritingFont.characters();
  const family = createValue(initialFamily);
  const progress = createValue<FontProgress>({ status: "IDLE" });
  const font = createValue<HandwrittenFont | undefined>(undefined);
  // The number of the latest photo. Each step of an earlier one checks it and stops, so only the latest shows.
  let latestRequest = 0;
  // The scan the latest font came from, with every box traced, which exporting builds again under the family name.
  let latestScan: Scan | undefined = undefined;

  const familyName = () => family.get().trim() || DEFAULT_FAMILY;
  const isLatest = (request: number) => request === latestRequest;

  const make = async (
    request: number,
    photo: Image,
    decodeMilliseconds: number
  ) => {
    const started = performance.now();
    progress.set({ status: "FINDING" });
    const scan = await HandwritingFont.scan(photo);
    if (!isLatest(request)) {
      return;
    }
    const found = performance.now();
    const boxCount = characters.length;
    const boxes: TracedBox[] = [];
    progress.set({ status: "TRACING", tracedCount: 0, boxCount });
    await scan.traceAll((box) => {
      if (!isLatest(request)) {
        return;
      }
      boxes.push(box);
      progress.set({
        status: "TRACING",
        tracedCount: boxes.length,
        boxCount,
        character: characters.charAt(box.index),
      });
    });
    if (!isLatest(request)) {
      return;
    }
    const traced = performance.now();
    // Checked here rather than as each box comes, where a throw would land outside this promise.
    const checkedBoxes = boxes.map(parseTracedBox);
    const missingCharacters = checkedBoxes
      .flatMap((box) => (box.hasInk ? [] : [characters.charAt(box.index)]))
      .join("");
    progress.set({ status: "BUILDING" });
    const file = parseFontFile(await scan.buildFont(familyName()));
    if (!isLatest(request)) {
      return;
    }
    latestScan = scan;
    font.set({
      asset: registerFont(scan.fontData()),
      byteCount: file.byteCount,
      glyphCount: file.glyphCount,
      missingCharacters,
      timings: {
        decodeMilliseconds,
        findMilliseconds: found - started,
        traceMilliseconds: traced - found,
        slowestBoxMilliseconds: Math.max(
          0,
          ...checkedBoxes.map((box) => box.milliseconds)
        ),
        buildMilliseconds: file.milliseconds,
        totalMilliseconds: decodeMilliseconds + performance.now() - started,
      },
    });
    progress.set({ status: "READY" });
  };

  const fail = (error: unknown) => {
    progress.set({ status: "FAILED", message: messageOf(error) });
  };

  const start = (photo: Image, decodeMilliseconds: number) => {
    latestRequest += 1;
    const request = latestRequest;
    make(request, photo, decodeMilliseconds).catch((error: unknown) => {
      if (isLatest(request)) {
        fail(error);
      }
    });
  };

  return {
    characters,
    family,
    progress,
    font,
    choosePhoto: (source) => {
      // A phone without a camera throws before there's a promise, so the call starts inside one.
      Promise.resolve()
        .then(() => HandwritingFont.choosePhoto(source))
        .then(({ photo, decodeMilliseconds }) => {
          if (photo === undefined) {
            return;
          }
          start(photo, decodeMilliseconds);
        }, fail);
    },
    make: (photo) => {
      start(photo, 0);
    },
    exportFont: async () => {
      const scan = latestScan;
      if (scan === undefined) {
        throw new Error("No font has been made yet.");
      }
      const file = parseFontFile(await scan.buildFont(familyName()));
      await HandwritingFont.share(file.path);
    },
  };
};
