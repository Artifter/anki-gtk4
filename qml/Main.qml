import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtWebEngine
import AnkiQt

ApplicationWindow {
    id: win
    width: 900
    height: 700
    visible: true
    title: "Anki"

    Reviewer { id: reviewer }

    property bool answerShown: false
    property bool finished: false
    property var intervals: []

    function showCard() {
        finished = !reviewer.next_card()
        answerShown = false
        if (finished) {
            web.loadHtml("<h2 style='text-align:center;font-family:sans-serif;margin-top:30vh'>"
                         + "Congratulations! You have finished this deck for now.</h2>", "")
        } else {
            intervals = reviewer.intervals()
            web.loadHtml(reviewer.page(false), reviewer.media_url())
        }
        stack.currentIndex = 1
    }
    function showAnswer() {
        if (finished || answerShown) return
        answerShown = true
        web.loadHtml(reviewer.page(true), reviewer.media_url())
    }
    function rate(r) {
        if (!answerShown) return
        reviewer.answer(r)
        showCard()
    }

    Component.onCompleted: {
        const err = reviewer.open(reviewer.default_path())
        if (err !== "") errorLabel.text = "Could not open collection (close Anki first):\n" + err
        else decks.model = reviewer.deck_names()
    }

    StackLayout {
        id: stack
        anchors.fill: parent

        // Deck list
        ColumnLayout {
            Label { id: errorLabel; visible: text !== ""; wrapMode: Text.Wrap; Layout.margins: 16 }
            ListView {
                id: decks
                Layout.fillWidth: true
                Layout.fillHeight: true
                delegate: ItemDelegate {
                    width: ListView.view.width
                    text: modelData
                    onClicked: { reviewer.select_deck(index); win.showCard() }
                }
            }
        }

        // Reviewer
        ColumnLayout {
            spacing: 0
            ToolBar {
                Layout.fillWidth: true
                RowLayout {
                    ToolButton { text: "‹ Decks"; onClicked: stack.currentIndex = 0 }
                    ToolButton {
                        text: "Undo"
                        onClicked: { reviewer.undo(); win.showCard() }
                    }
                }
            }
            WebEngineView {
                id: web
                Layout.fillWidth: true
                Layout.fillHeight: true
            }
            RowLayout {
                Layout.fillWidth: true
                Layout.margins: 8
                visible: !win.finished
                Button {
                    visible: !win.answerShown
                    Layout.fillWidth: true
                    text: "Show Answer"
                    onClicked: win.showAnswer()
                }
                Repeater {
                    model: ["Again", "Hard", "Good", "Easy"]
                    Button {
                        visible: win.answerShown
                        Layout.fillWidth: true
                        text: modelData + (win.intervals[index] ? "  " + win.intervals[index] : "")
                        onClicked: win.rate(index + 1)
                    }
                }
            }
        }
    }

    Shortcut { sequences: ["Space", "Return"]; enabled: stack.currentIndex === 1
        onActivated: win.answerShown ? win.rate(3) : win.showAnswer() }
    Shortcut { sequence: "1"; enabled: stack.currentIndex === 1; onActivated: win.rate(1) }
    Shortcut { sequence: "2"; enabled: stack.currentIndex === 1; onActivated: win.rate(2) }
    Shortcut { sequence: "3"; enabled: stack.currentIndex === 1; onActivated: win.rate(3) }
    Shortcut { sequence: "4"; enabled: stack.currentIndex === 1; onActivated: win.rate(4) }
    Shortcut { sequence: StandardKey.Undo; onActivated: { reviewer.undo(); win.showCard() } }
}
