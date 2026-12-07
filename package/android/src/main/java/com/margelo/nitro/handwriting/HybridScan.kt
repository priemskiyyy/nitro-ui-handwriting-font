package com.margelo.nitro.handwriting

import android.os.Handler
import android.os.Looper
import com.margelo.nitro.core.ArrayBuffer
import com.margelo.nitro.core.Callback
import com.margelo.nitro.core.Promise
import com.margelo.nitro.core.invoke
import java.io.File
import java.util.concurrent.Executor

/**
 * A photo of the template being made into a font, on a thread of its own. NitroUI calls it on the main thread, and it
 * resolves and reports progress there.
 */
class HybridScan
internal constructor(
  private val core: ScanCore,
  private val thread: Executor,
) : HybridScanSpec() {
  // nitrogen asks every hybrid class for a companion, even one without static members.
  companion object : HybridScanSpec.Companion

  private val main = Handler(Looper.getMainLooper())

  /** The last font built, which the scan's thread hands to the main thread. */
  private var lastFont: ByteArray? = null

  override val memorySize: Long
    get() = core.byteCount

  override fun traceAll(onBox: Callback<(box: TracedBox) -> Unit>): Promise<Unit> {
    checkMainThread()
    val promise = Promise<Unit>()
    thread.execute {
      for (index in 0 until HandwritingCore.characterCount()) {
        val (hasInk, milliseconds) = measure { core.trace(index) }
        val box = TracedBox(index.toDouble(), hasInk, milliseconds)
        main.post { onBox(box) }
      }
      main.post { promise.resolve(Unit) }
    }
    return promise
  }

  override fun buildFont(family: String): Promise<FontFile> {
    checkMainThread()
    val folder = handwritingFolder()
    val promise = Promise<FontFile>()
    thread.execute {
      val built = runCatching {
        val (data, milliseconds) = measure { core.font(family, folder) }
        val file = File(folder, fileName(family))
        file.writeBytes(data)
        FontFile(file.path, data.size.toDouble(), core.glyphCount.toDouble(), milliseconds) to data
      }
      main.post {
        promise.settle(
          built.map { (font, data) ->
            lastFont = data
            font
          }
        )
      }
    }
    return promise
  }

  override fun fontData(): ArrayBuffer {
    checkMainThread()
    return ArrayBuffer.copy(checkNotNull(lastFont) { "No font has been built from this scan yet." })
  }

  /** The font's file name: the family name, with what a file name can't hold left out. */
  private fun fileName(family: String): String {
    val name = family.filterNot { it == '/' || it == '\\' || it == ':' || it.isISOControl() }.trim()
    if (name.isEmpty() || name.startsWith('.')) return "Handwriting.ttf"
    return "$name.ttf"
  }
}
