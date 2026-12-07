import { Android, type HybridObject, iOS } from "nitro-core";
import type { Image } from "nitro-ui-renderer/hybrids";

import type { Scan } from "./Scan.nitro";

/** Where a photo comes from: the camera, or the photo library, which simulators and emulators have in its place. */
export type PhotoSource = "CAMERA" | "LIBRARY";

/** The photo taken or picked, upright, or none, when the camera or the library was closed without one. */
export type ChosenPhoto = {
  photo?: Image;
  /**
   * How long decoding the photo took, upright and no bigger than 12 megapixels: part of the wait from photo to font.
   * 0 for the iPhone camera's, which UIKit hands over decoded.
   */
  decodeMilliseconds: number;
};

/**
 * Handwriting made into a font, on the phone: the template to print, a photo of it filled in, and a scan that traces
 * each box and builds the font, all offline.
 */
@iOS({
  language: "swift",
  implementation: { className: "HybridHandwritingFont" },
})
@Android({
  language: "kotlin",
  implementation: { className: "HybridHandwritingFont" },
})
export declare class HandwritingFont extends HybridObject {
  /** The characters the template has a box for, in the order of its boxes: row by row, from the top left. */
  static characters(): string;

  /**
   * Writes the template, an A4 PDF with a box for each character, to a `handwriting` folder in the app's temporary
   * folder (the cache on Android), and resolves with its path, ready for `share`.
   */
  static writeTemplate(): Promise<string>;

  /**
   * Shows the camera or the photo library, and resolves once a photo is taken or picked, or the camera or library is
   * closed without one. Neither needs a permission on Android, and the library needs none on iOS; the camera asks for
   * one the first time on iOS.
   *
   * @throws If the phone has no camera, as simulators don't.
   */
  static choosePhoto(source: PhotoSource): Promise<ChosenPhoto>;

  /**
   * Finds the template in `photo`, on a thread of its own, away from the main thread and JavaScript: the four black
   * squares in its corners give where each box is.
   *
   * @throws If the four black squares aren't all in the photo.
   */
  static scan(photo: Image): Promise<Scan>;

  /**
   * Opens the share sheet for the file at `path`, such as the template or a font, so it can be printed, sent or saved.
   * Resolves once the sheet is up on iOS, and once the system's chooser is asked for on Android.
   *
   * On Android, another app reads the file through the app's FileProvider, with the authority
   * `<applicationId>.handwriting`, which shares the `handwriting` folder of the cache. NitroUI doesn't merge a module's
   * manifest, so the app declares it, as the README shows.
   *
   * @throws If there's no file at `path`, or on Android, if it's outside the folder the FileProvider shares.
   */
  static share(path: string): Promise<void>;
}

export * from "#nitro/HandwritingFont";
