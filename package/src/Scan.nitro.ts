import { Android, type HybridObject, iOS } from "nitro-core";

/** A box of the template, traced. */
export type TracedBox = {
  /** Which box, from 0, in the order of `HandwritingFont.characters()`. */
  index: number;
  /** Whether it had writing in it. An empty box gives the font no glyph for its character. */
  hasInk: boolean;
  /** How long cutting it out, finding its ink and tracing it took. */
  milliseconds: number;
};

/** A font built from a scan, written to a file. `Scan.fontData()` has its bytes, for `Fonts.registerFont`. */
export type FontFile = {
  path: string;
  byteCount: number;
  /** How many characters it has a glyph for: the boxes that had writing in them. */
  glyphCount: number;
  /** How long writing the source and compiling it with fontc took. */
  milliseconds: number;
};

/** A photo of the filled-in template, with its page found, ready to trace box by box and become a font. */
@iOS({ language: "swift", implementation: { className: "HybridScan" } })
@Android({ language: "kotlin", implementation: { className: "HybridScan" } })
export declare class Scan extends HybridObject {
  /**
   * Traces every box in turn on the scan's thread, and calls `onBox` on the main thread as each is done, so progress
   * can show. Resolves once the last box is traced.
   */
  traceAll(onBox: (box: TracedBox) => void): Promise<void>;

  /**
   * Builds a font named `family` from the boxes traced, writes it to the `handwriting` folder as a TrueType file, and
   * resolves with it.
   *
   * @throws If no box had writing in it, or fontc couldn't compile the font.
   */
  buildFont(family: string): Promise<FontFile>;

  /**
   * The bytes of the last font `buildFont` built. They aren't part of `FontFile`, since Swift's C++ interop can't
   * expose a struct that holds an `ArrayBuffer`.
   *
   * @throws If no font has been built yet.
   */
  fontData(): ArrayBuffer;
}

export * from "#nitro/Scan";
