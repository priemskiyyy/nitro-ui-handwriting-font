# nitro-ui-handwriting-font

Write the alphabet on a printed sheet, take a photo, and the phone turns your handwriting into a real font, offline. The letters show up on screen as they're traced, the app's headline switches to your handwriting, and Export hands the `.ttf` to the share sheet: AirDrop it to a Mac, open it in Font Book, and type with it in Pages. Everything runs in Rust on the phone: [vtracer](https://github.com/visioncortex/vtracer) traces the letters and [fontc](https://github.com/googlefonts/fontc), the compiler Google Fonts builds its fonts with, compiles them.

> [!WARNING]
> An experiment, not meant for apps in production. It's for NitroUI 0.3 on iOS and Android, and NitroUI itself is in alpha.

## Using it

It isn't on npm, as it's an experiment. To try it in an app, pack it from this repo, which builds the Rust library for iOS and Android first and needs the tools under [Build and test](#build-and-test), then add the tarball:

```sh
git clone https://github.com/priemskiyyy/nitro-ui-handwriting-font
cd nitro-ui-handwriting-font/package && npm pack
cd <your app> && pnpm add <path to>/nitro-ui-handwriting-font/package/nitro-ui-handwriting-font-0.1.0.tgz
```

Then run `nitro-ui prepare` and rebuild the app. The tarball carries the Rust library built for iOS 16 and later, on arm64 devices and simulators, and for Android 8 and later on arm64 phones and emulators, so the app itself needs no Rust. Picking or taking a photo needs Android 9, for ImageDecoder.

```tsx
import { Text, TextInput } from "nitro-ui-renderer";
import {
  HandwritingFont,
  useFontMaker,
  useHandwritingValue,
} from "nitro-ui-handwriting-font";

// The template, as a PDF in the share sheet, to print.
await HandwritingFont.share(await HandwritingFont.writeTemplate());

const maker = useFontMaker({ initialFamily: "My Handwriting" });
const progress = useHandwritingValue(maker.progress); // IDLE, FINDING, TRACING (42 of 75), BUILDING, READY or FAILED
const font = useHandwritingValue(maker.font, (made) => {
  // Runs once per font made, with the latest callback: a haptic, a log.
});

maker.choosePhoto("CAMERA"); // or "LIBRARY": the photo becomes a font, and progress says how it's going
maker.make(image); // or a NitroUI Image got some other way

<Text font={font?.asset} fontSize={44}>
  Hello
</Text>;
<TextInput
  defaultValue="My Handwriting"
  onTextChanged={({ text }) => maker.family.set(text)}
/>;

await maker.exportFont(); // builds it again under the family name, and opens the share sheet
```

### Values, like Reanimated's

A font maker is a handful of values, each read on its own, so a component re-renders only when the value it reads changes: a progress bar 75 times a scan, the text once per font. `useHandwritingValue` reads one through `useSyncExternalStore`, and its optional callback goes through `useEffectEvent`, so it always sees the latest props without subscribing again.

- `maker.progress` and `maker.font` are read-only `ObservableValue`s.
- `maker.family` is a `MutableValue`, set from anywhere, like a shared value: `maker.family.set("Grandma")`. Setting it costs nothing, as the name goes into the font only when it's exported.
- `createValue(initial)` makes a value of your own. The demo keeps its sample text in one, so typing re-renders the handwritten line and nothing else.

```tsx
const [sample] = useState(() => createValue("The quick brown fox"));
// In the field:
<TextInput onTextChanged={({ text }) => sample.set(text)} />;
// Elsewhere, re-rendered alone:
const text = useHandwritingValue(sample);
```

A newer photo supersedes an older one still being read: the older one's steps stop as soon as they notice, so only the latest ever shows.

## How it works

1. **The template** is an A4 PDF the Rust crate draws with [pdf-writer](https://github.com/typst/pdf-writer): a box for each of 75 characters (A–Z, a–z, 0–9 and `. , ! ? ' " - ( ) & @ : ;`), each with light blue lines for the cap height, the x-height and the baseline, and a black square in each corner.
2. **The photo** is decoded upright and at most 12 megapixels, off the main thread: ImageIO on iOS, ImageDecoder on Android.
3. **The page.** The four squares are the solid, square dark blobs nearest the photo's corners, and they give the projection from the page to the photo, so the photo may be taken at an angle.
4. **Each box** is cut out of the photo through that projection, at 10 pixels a millimetre, in grey: each pixel's brightest channel, so the light blue guides stay near the paper's brightness while a black or blue pen sits well below it. The threshold between ink and paper is found for each box, with Otsu's method kept between 35 and 70 per cent of the paper's brightness, so shade across the page doesn't matter. Then [vtracer](https://github.com/visioncortex/vtracer) 1.0 traces it in its binary mode into cubic Bézier outlines. The boxes are traced one by one, so the app can show each as it's done.
5. **The font.** The outlines go into a UFO, the source format type designers use, through [norad](https://github.com/linebender/norad), placed so the template's baseline is the font's and its cap line is 700 units up. Then fontc compiles the UFO into a TrueType font, with a space, a no-break space, and curly quotes from the straight ones.

Everything after the photo runs on one worker thread of the module's own, never on the main thread, which NitroUI's JavaScript runs on.

### Why TrueType

vtracer outputs cubic curves, TrueType's `glyf` takes quadratic ones, and CFF would keep the cubics. fontc has no CFF backend: it compiles `glyf` and converts each cubic into quadratic splines with [kurbo](https://github.com/linebender/kurbo), within a thousandth of an em, about 0.03 millimetres at 12 points. That's well below the wobble of a pen. TrueType is also what every place a font goes takes without a second thought: iOS, Android, Font Book, Office and browsers.

## The numbers

Measured in the demo's Release build, picking the photo in the tests from the photo library: a 12-megapixel photo of the template drawn in Patrick Hand, at an angle, warmly and unevenly lit, slightly blurred and with sensor noise. Each range is over a few runs.

|                      | iPhone 17 simulator, iOS 27 | Android emulator, arm64 |
| -------------------- | --------------------------- | ----------------------- |
| From photo to font   | 0.22–0.24 s                 | 0.20–0.24 s             |
| Decoding the photo   | 87–109 ms                   | 51–54 ms                |
| Finding the page     | 43–46 ms                    | 30–31 ms                |
| Tracing 75 boxes     | 51–58 ms                    | 91–125 ms               |
| Compiling with fontc | 29–31 ms                    | 13–14 ms                |
| The font             | 22.5 KB, 75 characters      | 22.4 KB, 75 characters  |

Both machines are an M-series Mac, so these say the work is small, not how fast a phone does it. The iPhone 17 and the Galaxy A14 are still to measure, as is the size the library adds to an app. Every font passes [OTS](https://github.com/khaledhosny/ots), the sanitizer browsers and Android run fonts through, with no warnings.

## What NitroUI needed

- **`Text` shows a font made at runtime, with a cast.** `Fonts.registerFont(name, data)` registers the bytes on both platforms, and `Text` then draws with the name. But `Text`'s `font` prop takes a `FontAsset`, a string NitroUI brands only when a font file is imported at build time, so the module casts the name it registered. A public way to turn a registered name into a `FontAsset` would make that honest.
- **`TextInput` takes no font,** nor a size or a colour, so you can't type in your own handwriting. The demo types in the system font and shows the handwriting above.
- **Fonts can't be unregistered.** `Text` loads a font only when its name changes, so each font made gets a new name, and the old ones stay for as long as the app runs, about 23 KB each.
- **A struct with an `ArrayBuffer` breaks the Swift build.** nitrogen's Swift bridge defines the `ArrayBuffer` helpers once for each struct that holds one, and Swift's C++ interop rejects the second definition. So the font's bytes come from a method, `scan.fontData()`, rather than in the `FontFile` struct.
- **A multiline `TextInput` measures taller than its text,** so it can't grow a line at a time: given a `minHeight` and a `maxHeight`, it always takes the maximum. The demo's fields have a fixed height, and longer text scrolls inside them.
- **The keyboard.** `TextInput` has no Return key handling, so on iOS a one-line field's Return does nothing, and `ScrollView` neither hides the keyboard on a drag nor scrolls a focused field into view. The demo's fields are multiline and catch the newline, it puts the fields where the keyboard can't cover them, and it has a Done button above the keyboard.

## The demo

- **The steps** first: print the template, fill it in with a dark pen, photograph the page. **Camera**, **Photos** and **Template** do each.
- **The grid** shows the 75 characters in grey. A scan lights them up box by box as it traces, and once the font's made, they spring in, one after another, in your handwriting. Boxes left empty stay grey.
- **The headline**, "Your handwriting, as a real font.", is rewritten in your handwriting.
- **The card** shows the sample text in the handwriting, what the font is, and how long each step took. The name field and **Export** are at its top, where the keyboard never covers them.
- **The composer** at the bottom rides up with the keyboard. Return, **Done** or a tap on the headline or the grid puts the keyboard away.

## What's here

| Path             |                                                                                                                                                                                                  |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `src/`, `tests/` | The Rust crate: the template (`template.rs`), the page (`page.rs`), a box (`cell.rs`), the font (`font.rs`) and the C functions (`abi.rs`), tested through those functions.                      |
| `include/`       | The C header and module map that Swift imports as `HandwritingCore`.                                                                                                                             |
| `package/`       | The Nitro module: its TypeScript (`src/`), the Swift (`ios/`) and the Kotlin and JNI (`android/`) that implement it, and `Package.swift`.                                                        |
| `example/`       | The demo app, with its iOS and Android projects.                                                                                                                                                 |
| `scripts/`       | `build-ios.sh` builds the crate into `package/Frameworks/HandwritingCore.xcframework`, `build-android.sh` into `package/android/libs`, and `third-party-notices.mjs` lists the crates they link. |

## Build and test

Rust from [rustup](https://rustup.rs), Node 24, pnpm 10, [Bun](https://bun.sh) 1.4 (NitroUI's CLI runs on it), and Xcode for iOS, or JDK 17 and the Android SDK with its NDK for Android. The tests check each font with OTS, from Python: `uv venv && uv pip install opentype-sanitizer` makes the `.venv` they look in, or set `OTS_PYTHON`.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cargo test                     # the core, through its C functions
cargo clippy --all-targets -- -D warnings
scripts/build-ios.sh           # the xcframework the module links (--simulator for the simulator alone)
pnpm install                   # also generates the module's bindings, with nitro-ui prepare
pnpm typecheck && pnpm lint && pnpm format:check
cd example
pnpm exec nitro-ui ios --device <UDID> --release   # builds the demo and opens it on that simulator
pnpm device <team ID>          # a Release build on the iPhone connected by cable
```

And for Android:

```sh
rustup target add aarch64-linux-android
scripts/build-android.sh       # the static libraries the module links
cd example
pnpm android --device <serial> --release   # builds the demo and opens it on that phone or emulator
```

`xcrun simctl addmedia <UDID> <photo>` puts a photo in a simulator's library, and `adb push <photo> /sdcard/Pictures/` in an emulator's. `cargo run --release --example spike` runs the whole pipeline on the tests' photo, says how long each step took, and writes the photo and the font to `target/spike/`, to try the demo with. `cargo run --release --example samples` does the same for every font in `samples/fonts/` (free ones from [Google Fonts](https://fonts.google.com/?category=Handwriting) work), each photographed on a different desk, and writes the photos to `samples/`, for showing several hands in the demo. They're typefaces, not anyone's handwriting.

After changing Cargo.lock, `node scripts/third-party-notices.mjs` writes the package's notices again.

## License

MIT. vtracer, fontc and norad are MIT or Apache-2.0, and NitroUI is MIT. The tests write in Patrick Hand by Patrick Wagesreiter, under the SIL Open Font License, which `tests/fonts/OFL.txt` has.
