use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("AnkiQt").qml_files(["qml/Main.qml"]))
        .qt_module("Gui")
        .qt_module("Qml")
        .qt_module("Quick")
        .qt_module("WebEngineQuick")
        .files(["src/reviewer.rs", "src/app.rs"])
        .cpp_file("cpp/app.cpp")
        .build();
}
