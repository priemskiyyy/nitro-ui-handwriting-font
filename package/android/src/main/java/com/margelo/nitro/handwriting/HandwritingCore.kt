package com.margelo.nitro.handwriting

import android.graphics.Bitmap

/**
 * handwriting_core's C functions, through the JNI bridge in android/jni. A scan is a handle that only these functions
 * read. Text crosses as UTF-8 bytes, since JNI's own strings are a modified UTF-8 that mangles emoji.
 */
internal object HandwritingCore {
  @JvmStatic external fun characterCount(): Int

  /** The character the box at `index` is for, as a Unicode code point. */
  @JvmStatic external fun character(index: Int): Int

  /** The template as a PDF, or null if it couldn't be written. */
  @JvmStatic external fun templatePdf(): ByteArray?

  /**
   * Finds the template in an ARGB_8888 photo, reading its pixels where they are. Returns 0 when the four black squares
   * aren't all in the photo.
   */
  @JvmStatic external fun scanCreate(photo: Bitmap): Long

  @JvmStatic external fun scanDestroy(scan: Long)

  /** Traces the box at `index`, and says whether it had writing in it. */
  @JvmStatic external fun scanTrace(scan: Long, index: Int): Boolean

  @JvmStatic external fun scanGlyphCount(scan: Long): Int

  /** The font built from the boxes traced, as TrueType, or null if it couldn't be built. */
  @JvmStatic external fun scanFont(scan: Long, family: ByteArray, directory: ByteArray): ByteArray?

  /** Why the last `scanFont` built no font, as UTF-8. */
  @JvmStatic external fun scanFailure(scan: Long): ByteArray
}
