# anki-gtk: review-only Anki client (GTK4 + Rust)

Uses Anki's own Rust core (release 26.11) (`rslib`) directly; only the UI is new.

**Linux only.** WebKitGTK, which shows the cards, isn't available on macOS.

## Build deps (Fedora / Debian names)
- gtk4-devel / libgtk-4-dev
- webkitgtk6.0-devel / libwebkitgtk-6.0-dev
- protobuf-compiler (rslib generates protobuf code at build time)

    cargo run --release -- "/path/to/collection.anki2"

**Close Anki desktop first.** Both apps lock the same SQLite file.

## Has
deck list, queue from the real scheduler (FSRS/SM-2, learning steps, limits),
card rendering with Anki's templates + note-type CSS, local media, answer buttons,
keys (Space/Enter, 1-4), and review logging.

## TODO
- sync: `col.normal_sync(...)` with an `AnkiWeb` login (async, so run it on a thread)
- audio: handle `[anki:play:...]` av tags (gstreamer)
- MathJax: bundle it and add a <script src>
- undo: `col.undo()`
- due counts in the deck list: `col.deck_tree(Some(TimestampSecs::now()))`
- interval labels on the buttons: `col.describe_next_states(&qc.states)`

## Build notes
- `.cargo/config.toml` sets `DESCRIPTORS_BIN`, because rslib's default path to the
  generated protobuf descriptors breaks with newer cargo build-dir layouts.
- `tokio` with `full` features is listed explicitly: rslib needs features that only
  its own workspace enables.
