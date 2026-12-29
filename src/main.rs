use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Instant};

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
use gtk::{glib, prelude::*};
use webkit::prelude::*;

struct State {
    col: Collection,
    media_uri: String,
    current: Option<Current>,
    shown_at: Instant,
}

/// The card being reviewed (Anki keeps its QueuedCard type private).
#[derive(Clone)]
struct Current {
    id: CardId,
    states: SchedulingStates,
}

type Shared = Rc<RefCell<State>>;

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id("org.example.AnkiGtk").build();
    app.connect_activate(build_ui);
    app.run_with_args::<&str>(&[])
}

fn collection_path() -> PathBuf {
    std::env::args().nth(1).map(PathBuf::from).unwrap_or_else(|| {
        let home = std::env::var("HOME").unwrap();
        PathBuf::from(format!("{home}/.local/share/Anki2/User 1/collection.anki2"))
    })
}

fn build_ui(app: &gtk::Application) {
    let path = collection_path();
    let media = path.with_extension("media");
    let col = CollectionBuilder::new(&path)
        .set_media_paths(media.clone(), path.with_extension("mdb"))
        .build()
        .expect("open collection (close Anki desktop first)");

    let state: Shared = Rc::new(RefCell::new(State {
        col,
        media_uri: format!("file://{}/", media.display()),
        current: None,
        shown_at: Instant::now(),
    }));

    let window = gtk::ApplicationWindow::builder()
        .application(app).title("Anki (GTK)").default_width(900).default_height(700).build();
    let stack = gtk::Stack::new();

    // ---- deck list page ----
    let deck_list = gtk::ListBox::new();
    deck_list.add_css_class("boxed-list");
    let decks = state.borrow_mut().col.get_all_deck_names(true).unwrap_or_default();
    for (id, name) in &decks {
        let row = gtk::ListBoxRow::new();
        row.set_child(Some(&gtk::Label::builder().label(name).xalign(0.0).margin_start(12).margin_top(8).margin_bottom(8).build()));
        unsafe { row.set_data("deck-id", id.0) };
        deck_list.append(&row);
    }
    let deck_scroll = gtk::ScrolledWindow::builder().child(&deck_list).vexpand(true).build();
    stack.add_named(&deck_scroll, Some("decks"));

    // ---- reviewer page ----
    let web = webkit::WebView::new();
    web.set_vexpand(true);
    let show_btn = gtk::Button::with_label("Show Answer (Space)");
    let answer_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    answer_box.set_homogeneous(true);
    let rating_btns: Vec<(Rating, gtk::Button)> = [
        (Rating::Again, "Again (1)"), (Rating::Hard, "Hard (2)"),
        (Rating::Good, "Good (3)"), (Rating::Easy, "Easy (4)"),
    ].into_iter().map(|(r, l)| { let b = gtk::Button::with_label(l); answer_box.append(&b); (r, b) }).collect();
    let controls = gtk::Stack::new();
    controls.add_named(&show_btn, Some("show"));
    controls.add_named(&answer_box, Some("answer"));
    let back = gtk::Button::with_label("← Decks");
    let reviewer = gtk::Box::new(gtk::Orientation::Vertical, 6);
    reviewer.set_margin_bottom(6);
    reviewer.append(&back);
    reviewer.append(&web);
    reviewer.append(&controls);
    stack.add_named(&reviewer, Some("review"));

    // ---- logic ----
    let next_card = {
        let (state, web, controls, stack) = (state.clone(), web.clone(), controls.clone(), stack.clone());
        Rc::new(move || {
            let mut st = state.borrow_mut();
            let next = st.col.get_queued_cards(1, false).ok().and_then(|q| q.cards.into_iter().next());
            match next {
                None => {
                    st.current = None;
                    web.load_html("<h2 style='text-align:center;font-family:sans-serif'>Congratulations! Deck finished.</h2>", None);
                }
                Some(qc) => {
                    let qc = Current { id: qc.card.id(), states: qc.states };
                    let html = render(&mut st.col, &qc, false);
                    web.load_html(&html, Some(&st.media_uri.clone()));
                    st.current = Some(qc);
                    st.shown_at = Instant::now();
                }
            }
            controls.set_visible_child_name("show");
            stack.set_visible_child_name("review");
        })
    };

    let show_answer = {
        let (state, web, controls) = (state.clone(), web.clone(), controls.clone());
        Rc::new(move || {
            let mut st = state.borrow_mut();
            let Some(qc) = st.current.clone() else { return };
            let html = render(&mut st.col, &qc, true);
            web.load_html(&html, Some(&st.media_uri.clone()));
            controls.set_visible_child_name("answer");
        })
    };

    let answer = {
        let (state, next_card) = (state.clone(), next_card.clone());
        Rc::new(move |rating: Rating| {
            {
                let mut st = state.borrow_mut();
                let Some(qc) = st.current.take() else { return };
                let new_state = match rating {
                    Rating::Again => qc.states.again,
                    Rating::Hard => qc.states.hard,
                    Rating::Good => qc.states.good,
                    Rating::Easy => qc.states.easy,
                };
                let ms = st.shown_at.elapsed().as_millis().min(u32::MAX as u128) as u32;
                let mut ans = CardAnswer {
                    card_id: qc.id,
                    current_state: qc.states.current,
                    new_state,
                    rating,
                    answered_at: TimestampMillis::now(),
                    milliseconds_taken: ms,
                    custom_data: None,
                    from_queue: true,
                };
                if let Err(e) = st.col.answer_card(&mut ans) { eprintln!("answer failed: {e:?}"); }
            }
            next_card();
        })
    };

    {
        let (state, next_card) = (state.clone(), next_card.clone());
        deck_list.connect_row_activated(move |_, row| {
            let id: i64 = unsafe { *row.data::<i64>("deck-id").unwrap().as_ref() };
            let _ = state.borrow_mut().col.set_current_deck(DeckId(id));
            next_card();
        });
    }
    { let s = show_answer.clone(); show_btn.connect_clicked(move |_| s()); }
    for (r, b) in &rating_btns { let (a, r) = (answer.clone(), *r); b.connect_clicked(move |_| a(r)); }
    { let stack = stack.clone(); back.connect_clicked(move |_| stack.set_visible_child_name("decks")); }

    // keyboard shortcuts
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    {
        let (controls, stack) = (controls.clone(), stack.clone());
        keys.connect_key_pressed(move |_, key, _, _| {
            if stack.visible_child_name().as_deref() != Some("review") { return glib::Propagation::Proceed; }
            let answering = controls.visible_child_name().as_deref() == Some("answer");
            use gtk::gdk::Key;
            match key {
                Key::space | Key::Return if !answering => show_answer(),
                Key::space | Key::Return => answer(Rating::Good),
                Key::_1 if answering => answer(Rating::Again),
                Key::_2 if answering => answer(Rating::Hard),
                Key::_3 if answering => answer(Rating::Good),
                Key::_4 if answering => answer(Rating::Easy),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
    }
    window.add_controller(keys);

    window.set_child(Some(&stack));
    window.present();
}

/// Render a card via Anki's own template engine and wrap it in a page.
fn render(col: &mut Collection, qc: &Current, answer: bool) -> String {
    let out = match col.render_existing_card(qc.id, false, false) {
        Ok(o) => o,
        Err(e) => return format!("<pre>render error: {e:?}</pre>"),
    };
    let body = if answer { out.answer() } else { out.question() };
    // Anki strips [sound:..] into av tags; audio playback is left as a TODO.
    format!(
        r#"<!doctype html><html><head><meta charset="utf-8">
<style>{css}</style>
<script>window.MathJax={{tex:{{inlineMath:[['\\(','\\)']]}}}};</script>
</head><body class="card nightMode-off"><div id="qa">{body}</div></body></html>"#,
        css = out.css,
    )
}
