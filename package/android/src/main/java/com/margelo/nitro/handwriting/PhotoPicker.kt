package com.margelo.nitro.handwriting

import android.content.ActivityNotFoundException
import android.graphics.Bitmap
import android.graphics.ImageDecoder
import android.net.Uri
import android.os.Build
import androidx.activity.ComponentActivity
import androidx.activity.result.ActivityResultLauncher
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.FileProvider
import java.io.File
import java.util.concurrent.Executor

/**
 * The camera and the photo picker. Neither needs a permission: the picker grants the one photo picked, and the camera
 * app writes its photo to a file this app shares with it.
 */
internal object PhotoPicker {
  private const val CAMERA_FILE = "camera.jpg"

  /**
   * Shows the camera or the picker, and calls `onChosen` with the photo decoded and how many milliseconds decoding it
   * took, or with null if none was chosen.
   */
  fun choose(
    activity: ComponentActivity,
    source: PhotoSource,
    folder: File,
    decoding: Executor,
    onChosen: (Result<Pair<Bitmap, Double>?>) -> Unit,
  ) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.P) {
      throw UnsupportedOperationException("Reading a photo needs Android 9 or later.")
    }
    // Registering here rather than when the activity starts means a photo chosen while Android recreates the activity
    // is lost, which the portrait-only demo avoids.
    val key = "nitro-ui-handwriting-font.photo.${System.nanoTime()}"
    val decode = { open: () -> ImageDecoder.Source ->
      decoding.execute { onChosen(runCatching { measure { decodePhoto(open()) } }) }
    }
    if (source == PhotoSource.LIBRARY) {
      lateinit var launcher: ActivityResultLauncher<PickVisualMediaRequest>
      launcher =
        activity.activityResultRegistry.register(key, ActivityResultContracts.PickVisualMedia()) { uri ->
          launcher.unregister()
          if (uri == null) {
            onChosen(Result.success(null))
            return@register
          }
          decode { ImageDecoder.createSource(activity.contentResolver, uri) }
        }
      launcher.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
      return
    }
    if (source == PhotoSource.CAMERA) {
      val file = File(folder, CAMERA_FILE)
      val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.handwriting", file)
      lateinit var launcher: ActivityResultLauncher<Uri>
      launcher =
        activity.activityResultRegistry.register(key, ActivityResultContracts.TakePicture()) { isTaken ->
          launcher.unregister()
          if (!isTaken) {
            onChosen(Result.success(null))
            return@register
          }
          decode { ImageDecoder.createSource(file) }
        }
      try {
        launcher.launch(uri)
      } catch (error: ActivityNotFoundException) {
        launcher.unregister()
        throw IllegalStateException("This device has no camera app.", error)
      }
      return
    }
    throw IllegalArgumentException("There's no photo source $source.")
  }
}
