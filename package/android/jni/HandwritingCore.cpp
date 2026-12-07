// The JNI side of HandwritingCore.kt: each function passes its arguments to handwriting_core. Text crosses as UTF-8
// bytes, and a photo as its Bitmap, whose pixels Rust reads where Android keeps them: a 12-megapixel photo is 48 MB.

#include <android/bitmap.h>
#include <jni.h>

#include <vector>

#include "handwriting_core.h"

namespace {

HandwritingScan *scan(jlong handle) {
  return reinterpret_cast<HandwritingScan *>(handle);
}

jbyteArray byteArray(JNIEnv *env, const uint8_t *data, size_t length) {
  jbyteArray array = env->NewByteArray(static_cast<jsize>(length));
  if (array == nullptr) {
    return nullptr;
  }
  env->SetByteArrayRegion(array, 0, static_cast<jsize>(length), reinterpret_cast<const jbyte *>(data));
  return array;
}

std::vector<uint8_t> bytes(JNIEnv *env, jbyteArray array) {
  std::vector<uint8_t> copy(static_cast<size_t>(env->GetArrayLength(array)));
  env->GetByteArrayRegion(array, 0, static_cast<jsize>(copy.size()), reinterpret_cast<jbyte *>(copy.data()));
  return copy;
}

// Hands bytes from handwriting_core to Kotlin, and frees them.
jbyteArray takeBytes(JNIEnv *env, HandwritingBytes bytes) {
  if (bytes.data == nullptr) {
    return nullptr;
  }
  jbyteArray array = byteArray(env, bytes.data, bytes.length);
  handwriting_bytes_free(bytes);
  return array;
}

} // namespace

extern "C" {

JNIEXPORT jint JNICALL Java_com_margelo_nitro_handwriting_HandwritingCore_characterCount(JNIEnv *, jclass) {
  return static_cast<jint>(handwriting_character_count());
}

JNIEXPORT jint JNICALL Java_com_margelo_nitro_handwriting_HandwritingCore_character(JNIEnv *, jclass, jint index) {
  return static_cast<jint>(handwriting_character(static_cast<size_t>(index)));
}

JNIEXPORT jbyteArray JNICALL Java_com_margelo_nitro_handwriting_HandwritingCore_templatePdf(JNIEnv *env, jclass) {
  return takeBytes(env, handwriting_template_pdf());
}

JNIEXPORT jlong JNICALL Java_com_margelo_nitro_handwriting_HandwritingCore_scanCreate(JNIEnv *env, jclass,
                                                                                    jobject photo) {
  AndroidBitmapInfo info;
  if (AndroidBitmap_getInfo(env, photo, &info) != ANDROID_BITMAP_RESULT_SUCCESS ||
      info.format != ANDROID_BITMAP_FORMAT_RGBA_8888) {
    return 0;
  }
  void *pixels = nullptr;
  if (AndroidBitmap_lockPixels(env, photo, &pixels) != ANDROID_BITMAP_RESULT_SUCCESS) {
    return 0;
  }
  // The scan keeps a grey copy of its own, so the pixels are let go as soon as it's made.
  HandwritingScan *created = handwriting_scan_create(static_cast<const uint8_t *>(pixels), info.width, info.height,
                                                     info.stride);
  AndroidBitmap_unlockPixels(env, photo);
  return reinterpret_cast<jlong>(created);
}

JNIEXPORT void JNICALL Java_com_margelo_nitro_handwriting_HandwritingCore_scanDestroy(JNIEnv *, jclass, jlong handle) {
  handwriting_scan_destroy(scan(handle));
}

JNIEXPORT jboolean JNICALL Java_com_margelo_nitro_handwriting_HandwritingCore_scanTrace(JNIEnv *, jclass, jlong handle,
                                                                                      jint index) {
  return static_cast<jboolean>(handwriting_scan_trace(scan(handle), static_cast<size_t>(index)));
}

JNIEXPORT jint JNICALL Java_com_margelo_nitro_handwriting_HandwritingCore_scanGlyphCount(JNIEnv *, jclass,
                                                                                       jlong handle) {
  return static_cast<jint>(handwriting_scan_glyph_count(scan(handle)));
}

JNIEXPORT jbyteArray JNICALL Java_com_margelo_nitro_handwriting_HandwritingCore_scanFont(JNIEnv *env, jclass,
                                                                                       jlong handle,
                                                                                       jbyteArray family,
                                                                                       jbyteArray directory) {
  std::vector<uint8_t> familyBytes = bytes(env, family);
  std::vector<uint8_t> directoryBytes = bytes(env, directory);
  return takeBytes(env, handwriting_scan_font(scan(handle), familyBytes.data(), familyBytes.size(),
                                              directoryBytes.data(), directoryBytes.size()));
}

JNIEXPORT jbyteArray JNICALL Java_com_margelo_nitro_handwriting_HandwritingCore_scanFailure(JNIEnv *env, jclass,
                                                                                          jlong handle) {
  size_t length = 0;
  const uint8_t *message = handwriting_scan_failure(scan(handle), &length);
  return byteArray(env, message, length);
}

} // extern "C"
