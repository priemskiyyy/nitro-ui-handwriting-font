# Working on nitro-ui-handwriting-font

Read the README first: it says what each folder holds and how to build and test.

## Checks

Run what covers the change before calling it done:

- Rust: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. After changing the crate, `scripts/build-ios.sh`, since the module links the built xcframework, not the source.
- TypeScript: `pnpm typecheck`, `pnpm lint`, `pnpm format:check` from the root.
- Swift: build the demo (`cd example && pnpm exec nitro-ui ios --build-only`) with no warnings from the module.
- A new test has to fail first: break the code it covers and watch it fail.

## Privacy

Photos of real handwriting and the fonts made from them go in `private/`, which git ignores. They never go into a commit, a test or anywhere online: the tests write in Patrick Hand instead.

## Style

- Comments say why, not what. Names are full words, and booleans start with is, has, should, can, was or did.
- No switch, no else-if chains: early returns, and an if-chain over a union ends in `assertUnreachable`. No `??=`, `||=` or `&&=`, no `readonly`, and union values are UPPER_CASE.
- TypeScript: one component per file, typed `React.FunctionComponent<Props>` and exported as default; hooks first, then guards, then one return. No `useMemo`, `useCallback` or `memo`, since NitroUI runs the React Compiler. zod checks what comes from native code. Imports from `src` are absolute, like `hooks/useTapGesture`.
- Rust: clippy's pedantic lints, every `allow` says why, and every `unsafe` block has a `// SAFETY:` comment. Tests go through the C functions only, and their names are sentences.
- Swift follows the Nitro module rules: `final` classes, one type per file, extensions in `Type+name.swift`, and UIKit only on the main thread.
- Commit messages are one plain sentence, with a body that says why.
