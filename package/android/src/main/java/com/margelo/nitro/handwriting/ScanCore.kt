package com.margelo.nitro.handwriting

import android.graphics.Bitmap
import java.io.File

/**
 * A scan in the Rust core: a photo of the template with its page found, and the boxes traced so far. It's destroyed
 * with this object, and used only on its scan's thread.
 */
internal class ScanCore(photo: Bitmap) {
  private val scan: Long

  /** Roughly what the scan holds: the photo's brightness, a byte a pixel. */
  val byteCount = photo.width.toLong() * photo.height

  init {
    // Rust reads RGBA bytes, which is how a software ARGB_8888 bitmap lays out its pixels.
    val rgba = if (photo.config == Bitmap.Config.ARGB_8888) photo else photo.copy(Bitmap.Config.ARGB_8888, false)
    scan = HandwritingCore.scanCreate(rgba)
    check(scan != 0L) {
      "The four black squares in the template's corners aren't all in the photo. Take it again with the whole page in."
    }
  }

  val glyphCount: Int
    get() = HandwritingCore.scanGlyphCount(scan)

  /** Traces the box at `index`, and says whether it had writing in it. */
  fun trace(index: Int): Boolean = HandwritingCore.scanTrace(scan, index)

  /** The font built from the boxes traced, named `family`, with its source written into `directory`. */
  fun font(family: String, directory: File): ByteArray =
    HandwritingCore.scanFont(scan, family.toByteArray(Charsets.UTF_8), directory.path.toByteArray(Charsets.UTF_8))
      ?: throw IllegalStateException(HandwritingCore.scanFailure(scan).toString(Charsets.UTF_8))

  @Suppress("ProtectedInFinal", "Unused")
  protected fun finalize() {
    HandwritingCore.scanDestroy(scan)
  }
}
