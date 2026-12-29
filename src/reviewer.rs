//! The QML-facing reviewer: a thin wrapper over Anki's Rust core.

use std::{path::PathBuf, pin::Pin, time::Instant};

use anki::{
    card::CardId,
    collection::{Collection, CollectionBuilder},
    decks::DeckId,
    scheduler::{
        answering::{CardAnswer, Rating},
        states::SchedulingStates,
    },
    timestamp::TimestampMillis,
};
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QString, QStringList};

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type Reviewer = super::ReviewerRust;

        /// Collection path from the command line, or Anki's default profile.
        #[qinvokable]
        fn default_path(self: &Reviewer) -> QString;
        /// Opens a collection; returns an error message, or "" on success.
        #[qinvokable]
        fn open(self: Pin<&mut Reviewer>, path: &QString) -> QString;
        #[qinvokable]
        fn deck_names(self: Pin<&mut Reviewer>) -> QStringList;
        #[qinvokable]
        fn select_deck(self: Pin<&mut Reviewer>, index: i32);
        /// Loads the next due card; false when there is none.
        #[qinvokable]
        fn next_card(self: Pin<&mut Reviewer>) -> bool;
        /// HTML page for the current side of the current card.
        #[qinvokable]
        fn page(self: Pin<&mut Reviewer>, answer: bool) -> QString;
        /// file:// URL of the media folder, used as the page's base URL.
        #[qinvokable]
        fn media_url(self: &Reviewer) -> QString;
        /// Next intervals for Again/Hard/Good/Easy, e.g. "<1m", "4d".
        #[qinvokable]
        fn intervals(self: Pin<&mut Reviewer>) -> QStringList;
        /// rating: 1 = Again, 2 = Hard, 3 = Good, 4 = Easy.
        #[qinvokable]
        fn answer(self: Pin<&mut Reviewer>, rating: i32);
        #[qinvokable]
        fn undo(self: Pin<&mut Reviewer>);
    }
}

struct Current {
    id: CardId,
    states: SchedulingStates,
    shown_at: Instant,
}

#[derive(Default)]
pub struct ReviewerRust {
    col: Option<Collection>,
    media: PathBuf,
    decks: Vec<DeckId>,
    current: Option<Current>,
}

fn default_collection() -> PathBuf {
    if let Some(p) = std::env::args().nth(1) {
        return p.into();
    }
    let home = std::env::var("HOME").unwrap_or_default();
    let base = if cfg!(target_os = "macos") {
        format!("{home}/Library/Application Support/Anki2")
    } else {
        format!("{home}/.local/share/Anki2")
    };
    format!("{base}/User 1/collection.anki2").into()
}

impl qobject::Reviewer {
    fn default_path(&self) -> QString {
        QString::from(default_collection().to_string_lossy().as_ref())
    }

    fn open(self: Pin<&mut Self>, path: &QString) -> QString {
        let path = PathBuf::from(path.to_string());
        let media = path.with_extension("media");
        let built = CollectionBuilder::new(&path)
            .set_media_paths(media.clone(), path.with_extension("mdb"))
            .build();
        let mut this = self.rust_mut();
        match built {
            Ok(col) => {
                this.col = Some(col);
                this.media = media;
                QString::default()
            }
            Err(e) => QString::from(format!("{e:?}").as_str()),
        }
    }

    fn deck_names(self: Pin<&mut Self>) -> QStringList {
        let mut this = self.rust_mut();
        let decks = match this.col.as_ref() {
            Some(col) => col.get_all_deck_names(true).unwrap_or_default(),
            None => vec![],
        };
        this.decks = decks.iter().map(|(id, _)| *id).collect();
        let mut list = QStringList::default();
        for (_, name) in decks {
            list.append(QString::from(name.as_str()));
        }
        list
    }

    fn select_deck(self: Pin<&mut Self>, index: i32) {
        let mut this = self.rust_mut();
        let Some(&deck) = this.decks.get(index as usize) else { return };
        if let Some(col) = this.col.as_mut() {
            let _ = col.set_current_deck(deck);
        }
    }

    fn next_card(self: Pin<&mut Self>) -> bool {
        let mut this = self.rust_mut();
        let next = this
            .col
            .as_mut()
            .and_then(|col| col.get_queued_cards(1, false).ok())
            .and_then(|q| q.cards.into_iter().next());
        this.current = next.map(|qc| Current {
            id: qc.card.id(),
            states: qc.states,
            shown_at: Instant::now(),
        });
        this.current.is_some()
    }

    fn page(self: Pin<&mut Self>, answer: bool) -> QString {
        let mut this = self.rust_mut();
        let this = &mut *this;
        let (Some(col), Some(cur)) = (this.col.as_mut(), this.current.as_ref()) else {
            return QString::default();
        };
        let html = match col.render_existing_card(cur.id, false, false) {
            Ok(out) => {
                let body = if answer { out.answer() } else { out.question() };
                format!(
                    "<!doctype html><html><head><meta charset=\"utf-8\">\
                     <style>{}</style></head>\
                     <body class=\"card\"><div id=\"qa\">{}</div></body></html>",
                    out.css, body
                )
            }
            Err(e) => format!("<pre>render error: {e:?}</pre>"),
        };
        QString::from(html.as_str())
    }

    fn media_url(&self) -> QString {
        QString::from(format!("file://{}/", self.media.display()).as_str())
    }

    fn intervals(self: Pin<&mut Self>) -> QStringList {
        let mut this = self.rust_mut();
        let this = &mut *this;
        let mut list = QStringList::default();
        if let (Some(col), Some(cur)) = (this.col.as_mut(), this.current.as_ref()) {
            for label in col.describe_next_states(&cur.states).unwrap_or_default() {
                list.append(QString::from(label.as_str()));
            }
        }
        list
    }

    fn answer(self: Pin<&mut Self>, rating: i32) {
        let mut this = self.rust_mut();
        let this = &mut *this;
        let (Some(col), Some(cur)) = (this.col.as_mut(), this.current.take()) else {
            return;
        };
        let (rating, new_state) = match rating {
            1 => (Rating::Again, cur.states.again),
            2 => (Rating::Hard, cur.states.hard),
            4 => (Rating::Easy, cur.states.easy),
            _ => (Rating::Good, cur.states.good),
        };
        let mut ans = CardAnswer {
            card_id: cur.id,
            current_state: cur.states.current,
            new_state,
            rating,
            answered_at: TimestampMillis::now(),
            milliseconds_taken: cur.shown_at.elapsed().as_millis().min(u32::MAX as u128) as u32,
            custom_data: None,
            from_queue: true,
        };
        if let Err(e) = col.answer_card(&mut ans) {
            eprintln!("answer failed: {e:?}");
        }
    }

    fn undo(self: Pin<&mut Self>) {
        if let Some(col) = self.rust_mut().col.as_mut() {
            let _ = col.undo();
        }
    }
}
