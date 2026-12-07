package com.margelo.nitro.handwriting

import android.graphics.Bitmap
import android.graphics.ImageDecoder
import android.os.Build
import androidx.annotation.RequiresApi
import kotlin.math.max
import kotlin.math.roundToInt

/** As big as a 12-megapixel photo, which is more than enough to trace the boxes from. */
private const val LONGEST_SIDE = 4032

/** Decodes a photo upright, as its EXIF orientation says, and no bigger than a 12-megapixel one. */
@RequiresApi(Build.VERSION_CODES.P)
internal fun decodePhoto(source: ImageDecoder.Source): Bitmap =
  ImageDecoder.decodeBitmap(source) { decoder, info, _ ->
    // The scan reads the pixels, which a hardware bitmap would have to copy back from the GPU first.
    decoder.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
    val longestSide = max(info.size.width, info.size.height)
    if (longestSide > LONGEST_SIDE) {
      val scale = LONGEST_SIDE.toDouble() / longestSide
      decoder.setTargetSize((info.size.width * scale).roundToInt(), (info.size.height * scale).roundToInt())
    }
  }
