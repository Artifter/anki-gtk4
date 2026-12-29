# anki-qt: review-only Anki client (Rust + Qt)

Uses Anki's own Rust core (`rslib`, release 26.11) for scheduling, card rendering
and answering. Only the interface is new: Qt Quick (QML) for the UI and
QtWebEngine to display cards, connected to Rust through [cxx-qt](https://github.com/KDAB/cxx-qt).

![screenshot](docs/screenshot.png)

## Build

Needs Rust, Qt 6 (with Qt Declarative and QtWebEngine), and `protoc`.
cxx-qt finds Qt through `qmake` on your `PATH` (or set `QMAKE=/path/to/qmake6`).

macOS:

    brew install qt protobuf
    cargo run --release

Ubuntu/Debian:

    sudo apt install qt6-base-dev qt6-declarative-dev qt6-webengine-dev \
      qml6-module-qtwebengine qml6-module-qtquick-controls \
      qml6-module-qtquick-layouts protobuf-compiler
    cargo run --release

By default it opens `User 1`'s collection from Anki's standard location. To open a
different one, pass its path:

    cargo run --release -- "/path/to/collection.anki2"

**Close Anki desktop first.** Both apps lock the same collection file.

## Has
- deck list
- cards in the real scheduler's order (FSRS/SM-2, learning steps, limits)
- cards rendered by Anki's templates with note-type CSS and local media
- answer buttons with next intervals, and undo
- keys: Space/Enter, 1–4, Ctrl/Cmd+Z
- review logging

## Layout
- `src/reviewer.rs`: the `Reviewer` QObject that QML calls; wraps rslib
- `qml/Main.qml`: the whole interface
- `cpp/app.cpp`: starts QtWebEngine, the Qt app and the QML engine

## TODO
- sync: `col.normal_sync(...)` with an AnkiWeb login (async, so run it off the UI thread)
- audio: `[anki:play:...]` av tags
- MathJax
- due counts in the deck list: `col.deck_tree(...)`

## Build notes
- `.cargo/config.toml` sets `DESCRIPTORS_BIN`, because rslib's default path to the
  generated protobuf descriptors breaks with newer cargo build-dir layouts.
- `tokio` with `full` features is listed explicitly: rslib needs features that only
  its own workspace enables.
