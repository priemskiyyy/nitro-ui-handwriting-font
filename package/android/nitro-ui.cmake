# NitroUI includes this after it builds the module's static library, which it links into its own runtime.
#
# The JNI bridge goes straight into the runtime: nothing calls it from C++, so in the static library the linker would
# leave it out, and Java finds native methods by their exported names. The bridge calls handwriting_core, the Rust library
# scripts/build-android.sh builds for each ABI.
target_sources(NitroUIRuntime PRIVATE "${CMAKE_CURRENT_LIST_DIR}/jni/HandwritingCore.cpp")
target_include_directories(NitroUIRuntime PRIVATE "${CMAKE_CURRENT_LIST_DIR}/libs/include")
# jnigraphics lets the bridge read a photo's pixels in its Bitmap.
target_link_libraries(NitroUIRuntime PRIVATE "${CMAKE_CURRENT_LIST_DIR}/libs/${ANDROID_ABI}/libhandwriting_core.a" jnigraphics)
