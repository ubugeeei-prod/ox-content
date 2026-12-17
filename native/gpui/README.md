# Native Markdown view

Use the `ox_content_gpui` crate from this directory in the tagged source tree.
It lives in a separate Cargo workspace to keep the GPU stack out of CLI,
WASM and server builds. Use the re-exported `gpui` types to match the pinned
mobile backend.

```sh
cargo run --manifest-path native/gpui/Cargo.toml --example reader -- README.md
```

The macOS example opens a Metal window. In an existing app, parse with
`Markdown::parse(source)?` on a worker, then create a
`cx.new(|_| MarkdownView::new(document))` on the UI thread. To refresh,
call `view.update(next_document, cx)` inside the entity update. Parsing
rebuilds the model. The variable-height list reuses measurements outside
the changed rows and creates elements for the viewport plus 240 px of overdraw.
Each code line has its own row.

## Mobile hosts

- On Android use an `android-activity` 0.6 NativeActivity host. Pass its
  `AndroidApp` and a parsed document to `mobile::run_android(app, document)`
  in `android_main`. The backend drives the event loop and GPU surface.
- On iOS link the Rust app as a static library. Call
  `mobile::run_ios(document)` from the main-thread UIKit launch callback.
  Forward display-link, touch and lifecycle events using
  `gpui_mobile::ios::ffi` from the re-exported mobile backend. The pinned
  iOS backend references camera and video symbols at compile time. This
  view never opens either device or requests camera access.

The host supplies the app bundle, signing, fonts and OS lifecycle. These are
Rust view APIs, with no browser or WebView. Mobile support is experimental.
Cross-checks use `cargo check --manifest-path native/gpui/Cargo.toml --target`
with `aarch64-apple-ios` or `aarch64-linux-android` after installing those
Rust targets.

Headings, paragraphs, emphasis, links, task lists, quotes, code, rules,
footnotes and table rows render as native text. Links are styled text,
images show alt text, and tables use text separators. Raw HTML and MDX are
omitted. This viewer does not run scripts, load remote resources or typeset TeX.
