package com.margelo.nitro.handwriting

import android.content.ClipData
import android.content.Intent
import android.os.Handler
import android.os.Looper
import android.webkit.MimeTypeMap
import androidx.core.content.FileProvider
import com.margelo.nitro.core.Promise
import com.margelo.nitro.renderer.AndroidHost
import com.margelo.nitro.renderer.HybridImage
import com.margelo.nitro.renderer.HybridImageSpec
import com.margelo.nitro.renderer.NativeImage
import java.io.File

/**
 * The template, the camera and the library, and the scans that make fonts. NitroUI calls it on the main thread, where
 * views live, and it resolves there.
 */
class HybridHandwritingFont : HybridHandwritingFontSpec() {
  companion object : HybridHandwritingFontSpec.Companion {
    private const val TEMPLATE_FILE = "Handwriting template.pdf"

    private val main = Handler(Looper.getMainLooper())
    private val decoding = workerThread("Handwriting photo")

    override fun characters(): String =
      buildString {
        for (index in 0 until HandwritingCore.characterCount()) appendCodePoint(HandwritingCore.character(index))
      }

    override fun writeTemplate(): Promise<String> {
      checkMainThread()
      val pdf = checkNotNull(HandwritingCore.templatePdf()) { "The template couldn't be written." }
      val file = File(handwritingFolder(), TEMPLATE_FILE)
      file.writeBytes(pdf)
      return Promise.resolved(file.path)
    }

    override fun choosePhoto(source: PhotoSource): Promise<ChosenPhoto> {
      checkMainThread()
      val promise = Promise<ChosenPhoto>()
      PhotoPicker.choose(AndroidHost.activity, source, handwritingFolder(), decoding) { chosen ->
        main.post {
          promise.settle(
            chosen.map { photo -> ChosenPhoto(photo?.first?.let(::HybridImage), photo?.second ?: 0.0) }
          )
        }
      }
      return promise
    }

    override fun scan(photo: HybridImageSpec): Promise<HybridScanSpec> {
      checkMainThread()
      val bitmap = requireNotNull(photo as? NativeImage) { "The photo isn't an image NitroUI made." }.bitmap
      val thread = workerThread("Handwriting scan")
      val promise = Promise<HybridScanSpec>()
      thread.execute {
        val found = runCatching { ScanCore(bitmap) }
        main.post { promise.settle(found.map { core -> HybridScan(core, thread) }) }
      }
      return promise
    }

    override fun share(path: String): Promise<Unit> {
      checkMainThread()
      val file = File(path)
      require(file.isFile) { "There's no file at $path to share." }
      val activity = AndroidHost.activity
      // Another app reads the file through the app's FileProvider, which shares only the handwriting folder.
      val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.handwriting", file)
      val type = MimeTypeMap.getSingleton().getMimeTypeFromExtension(file.extension) ?: "application/octet-stream"
      val intent =
        Intent(Intent.ACTION_SEND)
          .setType(type)
          .putExtra(Intent.EXTRA_STREAM, uri)
          .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
      // The chooser shows a preview of the file only when the clip data has it too.
      intent.clipData = ClipData.newRawUri(file.name, uri)
      activity.startActivity(Intent.createChooser(intent, null))
      return Promise.resolved(Unit)
    }
  }
}
