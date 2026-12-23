//! Text typed for a comment and not posted is lost only by Cancel: every other way its box closes, or another takes its
//! place, posts it or keeps it in the box.

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_engine::Edit;
use pdfcraft_render::Annotation;
use pdfcraft_ui_egui::comments::CommentTool;
use pdfcraft_ui_egui::{PdfCraftApp, QuickTool};

use crate::support;
use crate::support::AppHarness as _;

type App = Harness<'static, PdfCraftApp>;

/// Two empty 300×200 pages; the first has a text box, "Boxed", at its lower left and a note, "Noted", with a pop-up.
fn fixture(popup_open: bool) -> Vec<u8> {
    format!(
        "%PDF-1.7
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj
2 0 obj << /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >> endobj
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Annots [5 0 R 6 0 R 7 0 R] >> endobj
4 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] >> endobj
5 0 obj << /Type /Annot /Subtype /FreeText /Rect [10 10 70 30] /DA (/Helv 12 Tf 0 g) /T (Alpha) /NM (box) /Contents (Boxed) >> endobj
6 0 obj << /Type /Annot /Subtype /Text /Rect [10 170 30 190] /T (Alpha) /NM (note) /Contents (Noted) /Popup 7 0 R /Open {popup_open} >> endobj
7 0 obj << /Type /Annot /Subtype /Popup /Rect [60 60 220 180] /Parent 6 0 R /Open {popup_open} >> endobj
trailer << /Root 1 0 R >>
%%EOF"
    )
    .into_bytes()
}

const NOTED: (usize, usize) = (0, 1);

fn app(setup: impl FnOnce(&mut PdfCraftApp) + 'static) -> App {
    app_on(fixture(false), setup)
}

fn app_on(bytes: Vec<u8>, setup: impl FnOnce(&mut PdfCraftApp) + 'static) -> App {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        support::install_runtime(&cc.egui_ctx);
        let mut app = crate::control::new_app();
        let ctx = egui::Context::default();
        app.set_option(&ctx, "language", "en").unwrap();
        app.open_bytes(&ctx, "text.pdf", None, bytes).expect("opens");
        app.set_option(&ctx, "left", "closed").unwrap();
        app.set_option(&ctx, "author", "Tester").unwrap();
        app.set_option(&ctx, "zoom", "150").unwrap();
        setup(&mut app);
        app
    });
    h.run_steps(4);
    support::settle(&mut h);
    h
}

fn at(h: &App, x: f32, y: f32) -> Pos2 {
    let r = h.state().views[0].page_screen_rect(0).expect("page 1 on screen");
    pos2(r.left() + x / 300.0 * r.width(), r.top() + (200.0 - y) / 200.0 * r.height())
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}

fn click(h: &mut App, p: Pos2) {
    h.hover_at(p);
    h.run_steps(1);
    h.event(button(p, true));
    h.run_steps(1);
    h.event(button(p, false));
    h.run_steps(4);
}

fn click_pt(h: &mut App, x: f32, y: f32) {
    let p = at(h, x, y);
    click(h, p);
}

fn typed(h: &mut App, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(2);
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers }
}

fn press(h: &mut App, k: Key) {
    h.event(key(k, Modifiers::NONE));
    h.run_steps(4);
}

fn annotations(h: &App, tab: usize) -> Vec<Annotation> {
    h.state().session.get(h.state().views[tab].id).unwrap().info.annotations.clone()
}

fn texts(h: &App) -> Vec<String> {
    annotations(h, 0).iter().filter_map(|a| a.contents.clone()).filter(|t| !t.is_empty()).collect()
}

fn has(h: &App, text: &str) -> bool {
    texts(h).iter().any(|t| t == text)
}

fn card(h: &App) -> Option<String> {
    h.state().views[0].session.comments.composer.as_ref().map(|c| c.text.clone())
}

/// The tools whose card asks for a new comment's text on an empty part of the page.
const CARD_TOOLS: [&str; 2] = ["note", "freetext"];

/// A sticky note's card at the page's right, with `text` typed.
fn note_card(h: &mut App, text: &str) {
    tool_card(h, "note", text);
}

/// The card `tool` opens at the page's right, with `text` typed.
fn tool_card(h: &mut App, tool: &str, text: &str) {
    h.set_option("quick", tool).unwrap();
    click_pt(h, 200.0, 180.0);
    assert_eq!(card(h).as_deref(), Some(""), "the card opens");
    typed(h, text);
}

/// The text box's edit card, with `more` typed after its text.
fn edit_card(h: &mut App, more: &str) {
    let p = at(h, 40.0, 20.0);
    support::input::double_click(h, p);
    h.run_steps(4);
    assert_eq!(card(h).as_deref(), Some("Boxed"), "a double click edits the text box");
    typed(h, more);
}

fn undo(h: &mut App) {
    let ctx = h.ctx.clone();
    h.state_mut().undo(&ctx);
    h.run_steps(3);
}

#[test]
fn a_click_elsewhere_posts_each_kind_of_card_and_starts_no_other() {
    for pinned in [false, true] {
        for tool in ["note", "freetext", "callout", "caret"] {
            let mut h = app(move |app| app.comment_prefs.pinned = pinned);
            let before = texts(&h);
            h.set_option("quick", tool).unwrap();
            if tool == "callout" {
                let (a, b) = (at(&h, 120.0, 40.0), at(&h, 180.0, 180.0));
                h.hover_at(a);
                h.run_steps(1);
                h.drag_at(a);
                h.run_steps(1);
                h.hover_at(b);
                h.run_steps(1);
                h.drop_at(b);
                h.run_steps(3);
            } else {
                click_pt(&mut h, 180.0, 180.0);
            }
            assert_eq!(card(&h).as_deref(), Some(""), "{tool}: the card opens");
            typed(&mut h, "Żółć Привет Ωμέγα\nsecond line");
            click_pt(&mut h, 100.0, 60.0);
            assert_eq!(card(&h), None, "{tool}, pinned {pinned}: no card is left");
            assert!(has(&h, "Żółć Привет Ωμέγα\nsecond line"), "{tool}, pinned {pinned}: {:?}", texts(&h));
            assert_eq!(texts(&h).len(), before.len() + 1, "{tool}: one comment");
            assert_eq!(h.state().quick_tool != QuickTool::Select, pinned, "{tool}: the tool is put down as after Post");
            undo(&mut h);
            assert_eq!(texts(&h), before, "{tool}: one Undo takes it back");
        }
    }
}

/// On a slow frame the last letter and what follows it arrive together.
#[test]
fn the_last_letters_count_when_the_click_or_escape_comes_in_their_frame() {
    for escape in [false, true] {
        let mut h = app(|_| {});
        note_card(&mut h, "Fas");
        let p = at(&h, 100.0, 60.0);
        let mut events = vec![Event::Text("t".into())];
        if escape {
            events.push(key(Key::Escape, Modifiers::NONE));
        } else {
            events.extend([Event::PointerMoved(p), button(p, true), button(p, false)]);
        }
        support::input::one_frame(&mut h, events);
        h.run_steps(5);
        assert!(has(&h, "Fast"), "escape {escape}: {:?} {:?}", texts(&h), card(&h));
        assert_eq!(card(&h), None);
    }
}

#[test]
fn escape_posts_the_card_and_only_cancel_discards_it() {
    for (edit, tool) in [(true, ""), (false, "note"), (false, "freetext")] {
        let open = move |h: &mut App| if edit { edit_card(h, " again") } else { tool_card(h, tool, "Kept") };
        let text = if edit { "Boxed again" } else { "Kept" };
        let mut h = app(|_| {});
        let before = texts(&h);
        open(&mut h);
        press(&mut h, Key::Escape);
        assert_eq!(card(&h), None);
        assert!(has(&h, text), "Escape keeps it: {:?}", texts(&h));
        undo(&mut h);
        assert_eq!(texts(&h), before, "one Undo takes it back");

        for by in ["pointer", "keyboard", "screen reader"] {
            let mut h = app(|_| {});
            open(&mut h);
            let cancel = h.get_by_role_and_label(Role::Button, "Cancel");
            match by {
                "pointer" => {
                    let p = cancel.rect().center();
                    click(&mut h, p);
                }
                "keyboard" => {
                    cancel.focus();
                    h.run_steps(2);
                    press(&mut h, Key::Enter);
                }
                _ => {
                    cancel.click_accesskit();
                    h.run_steps(4);
                }
            }
            assert_eq!(card(&h), None, "Cancel by {by}");
            assert_eq!(texts(&h), before, "Cancel by {by} discards");
        }
    }
    // An empty card closes and creates nothing.
    let mut h = app(|_| {});
    let before = texts(&h);
    note_card(&mut h, " ");
    press(&mut h, Key::Escape);
    assert_eq!((card(&h), texts(&h)), (None, before));
}

#[test]
fn clicking_away_from_an_edit_saves_it() {
    let mut h = app(|_| {});
    edit_card(&mut h, " more");
    click_pt(&mut h, 250.0, 60.0);
    assert_eq!(card(&h), None);
    assert!(has(&h, "Boxed more"), "{:?}", texts(&h));
    undo(&mut h);
    assert!(has(&h, "Boxed"));
}

#[test]
fn choosing_another_tool_posts_the_card_and_keeps_that_tool() {
    for tool in CARD_TOOLS {
        let mut h = app(|_| {});
        tool_card(&mut h, tool, "Before the pen");
        h.set_option("quick", "ink").unwrap();
        h.run_steps(4);
        assert!(has(&h, "Before the pen"), "{:?}", texts(&h));
        assert_eq!(card(&h), None);
        assert_eq!(h.state().quick_tool, QuickTool::Comment(CommentTool::Ink));
    }
}

/// A command and a dialog close the card, as they close every popover.
#[test]
fn a_command_or_a_dialog_keeps_what_the_card_holds() {
    for tool in CARD_TOOLS {
        for command in ["view.zoom.in", "view.read_mode", "view.full_screen", "file.print", "app.preferences", "help.about"] {
            let mut h = app(|_| {});
            tool_card(&mut h, tool, "Under it");
            support::fire_menu(&mut h, command);
            h.run_steps(6);
            assert!(has(&h, "Under it") || card(&h).as_deref() == Some("Under it"), "{command}: {:?} {:?}", texts(&h), card(&h));
        }
    }
}

#[test]
fn opening_another_card_posts_the_first() {
    let mut h = app(|_| {});
    note_card(&mut h, "First");
    let p = at(&h, 100.0, 60.0);
    h.hover_at(p);
    h.run_steps(1);
    for pressed in [true, false] {
        h.event(Event::PointerButton { pos: p, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        h.run_steps(2);
    }
    let row = h.query_all_by(|n| n.role() == Role::MenuItem && n.label().is_some_and(|l| l.contains("sticky note") || l == "Add comment")).next();
    row.expect("the page menu adds a note").click();
    h.run_steps(5);
    assert!(has(&h, "First"), "{:?}", texts(&h));
    assert_eq!(card(&h).as_deref(), Some(""), "the new card is open");
}

#[test]
fn another_page_or_tab_leaves_the_card_as_it_was() {
    for tool in CARD_TOOLS {
        // Scrolled out of view and back.
        let mut h = app(|app| app.set_option(&egui::Context::default(), "zoom", "300").unwrap());
        tool_card(&mut h, tool, "Scrolled");
        for fraction in [0.9, 0.0] {
            h.state_mut().views[0].view.go_to_fraction(0, fraction);
            h.run_steps(4);
        }
        typed(&mut h, " on");
        assert_eq!(card(&h).as_deref(), Some("Scrolled on"));

        let mut h = app(|app| app.set_option(&egui::Context::default(), "layout", "single").unwrap());
        tool_card(&mut h, tool, "Waits");
        h.state_mut().views[0].view.go_to(1);
        h.run_steps(4);
        h.state_mut().views[0].view.go_to(0);
        h.run_steps(4);
        assert!(has(&h, "Waits") || card(&h).as_deref() == Some("Waits"));

        let ctx = h.ctx.clone();
        h.state_mut().open_bytes(&ctx, "other.pdf", None, fixture(false)).unwrap();
        h.run_steps(4);
        h.state_mut().active = Some(0);
        h.run_steps(4);
        // Typing on adds to it.
        typed(&mut h, " here");
        press(&mut h, Key::Escape);
        assert!(has(&h, "Waits here"), "{:?} {:?}", texts(&h), card(&h));
    }
}

/// Closing asks about typing as about any unsaved change; a save has it in the file.
#[test]
fn closing_asks_and_saving_writes_what_the_card_holds() {
    for tool in CARD_TOOLS {
        let mut h = app(|_| {});
        tool_card(&mut h, tool, "In the file");
        let ctx = h.ctx.clone();
        h.state_mut().request_close_tab(&ctx, 0);
        h.run_steps(3);
        assert_eq!(h.state().views.len(), 1, "{tool}: the tab stays");
        assert!(h.query_all_by_label_contains("Save changes to “text.pdf”").next().is_some(), "it asks");

        // So does closing the window.
        let mut h = app(|_| {});
        h.ctx.set_os(egui::os::OperatingSystem::Nix);
        tool_card(&mut h, tool, "In the file");
        h.event(key(Key::Q, Modifiers::COMMAND));
        h.run_steps(4);
        assert!(support::dialog_open(&h), "{tool}: closing the window asks");

        let file = std::env::temp_dir().join(format!("pdfcraft-comment-typing-{}.pdf", std::process::id()));
        std::fs::write(&file, fixture(false)).unwrap();
        let mut h = app(|_| {});
        let ctx = h.ctx.clone();
        h.state_mut().close_tab(0);
        h.state_mut().open_bytes(&ctx, "text.pdf", Some(file.to_string_lossy().into_owned()), fixture(false)).unwrap();
        h.run_steps(4);
        support::settle(&mut h);
        tool_card(&mut h, tool, "In the file");
        assert!(h.state_mut().save_active(&ctx, pdfcraft_ui_egui::SaveTarget::InPlace), "saved");
        let saved = std::fs::read(&file).unwrap();
        std::fs::remove_file(&file).unwrap();
        let h = app_on(saved, |_| {});
        assert!(has(&h, "In the file"), "{:?}", texts(&h));
    }
}

#[test]
fn undo_and_redo_keep_the_open_card() {
    let mut h = app(|_| {});
    let ctx = h.ctx.clone();
    assert!(h.state_mut().apply_edit(&ctx, Edit::InsertBlankPage { at: 2, width: 300.0, height: 200.0 }));
    h.run_steps(3);
    note_card(&mut h, "Still here");
    undo(&mut h);
    assert_eq!(card(&h).as_deref(), Some("Still here"));
    h.state_mut().redo(&ctx);
    h.run_steps(3);
    assert_eq!(card(&h).as_deref(), Some("Still here"));

    // The comment being edited goes with the step taken back: its text stays, as a new note's.
    let mut h = app(|_| {});
    assert!(h.state_mut().apply_edit(&ctx, Edit::DeleteAnnotation { page: 0, index: 1 }));
    undo(&mut h);
    edit_card(&mut h, " and on");
    h.state_mut().redo(&ctx);
    h.run_steps(3);
    assert_eq!(card(&h).as_deref(), Some("Boxed and on"), "the edit follows its comment");
    press(&mut h, Key::Escape);
    assert!(has(&h, "Boxed and on") && !has(&h, "Boxed"), "{:?}", texts(&h));
}

/// The comment being typed goes in before its page moves away.
#[test]
fn a_page_edit_posts_the_card_first() {
    let mut h = app(|_| {});
    note_card(&mut h, "Moves along");
    let ctx = h.ctx.clone();
    assert!(h.state_mut().apply_edit(&ctx, Edit::InsertBlankPage { at: 0, width: 300.0, height: 200.0 }));
    h.run_steps(3);
    let note = annotations(&h, 0).into_iter().find(|a| a.contents.as_deref() == Some("Moves along")).expect("posted");
    assert_eq!(note.page, 1, "on the page it was typed on");
}

#[test]
fn an_edit_in_the_other_pane_posts_the_card_first() {
    let mut h = app(|_| {});
    note_card(&mut h, "This pane");
    support::fire_menu(&mut h, "view.split");
    h.run_steps(4);
    if h.state().views.len() < 2 {
        panic!("split view opens a second tab");
    }
    let other = h.state().active.unwrap();
    h.state_mut().views[other].session.pending_edit = Some(Edit::SetAnnotationContents { page: 0, index: 0, text: "That pane".into() });
    h.run_steps(5);
    assert!(has(&h, "This pane") && has(&h, "That pane"), "{:?}", texts(&h));
}

#[test]
fn a_reply_typed_in_the_panel_is_posted_when_another_comment_is_picked() {
    for save in [false, true] {
        let mut h = app(|app| {
            app.set_option(&egui::Context::default(), "panel", "comments").unwrap();
            app.views[0].session.comments.select_only(NOTED);
        });
        let reply = h.query_all_by(|n| n.placeholder().is_some_and(|p| p.contains("reply"))).next().expect("the reply box");
        reply.click();
        h.run_steps(2);
        typed(&mut h, "My answer");
        if save {
            let ctx = h.ctx.clone();
            h.state_mut().request_close_tab(&ctx, 0);
            h.run_steps(3);
            assert_eq!(h.state().views.len(), 1, "closing asks about it");
            continue;
        }
        // A click on the empty page leaves the reply in its box.
        click_pt(&mut h, 250.0, 60.0);
        assert!(has(&h, "My answer") || h.state().views[0].session.comments.panel.reply == "My answer");
        click_pt(&mut h, 40.0, 20.0);
        let answer = annotations(&h, 0).into_iter().find(|a| a.contents.as_deref() == Some("My answer")).expect("posted");
        assert_eq!(answer.parent, Some(NOTED), "to the comment it was typed under");
        assert!(h.state().views[0].session.comments.panel.reply.is_empty(), "and not left under the other");
        undo(&mut h);
        assert!(!has(&h, "My answer"), "one Undo");
    }
}

#[test]
fn an_edit_typed_in_the_panel_is_kept_by_escape_and_by_another_card() {
    for escape in [false, true] {
        let mut h = app(|app| {
            app.set_option(&egui::Context::default(), "panel", "comments").unwrap();
            app.views[0].session.comments.select_only(NOTED);
        });
        let id = pdfcraft_ui_egui::comments::thread_id(NOTED.0, NOTED.1);
        h.state_mut().views[0].session.comments.panel.edit(id, 0, "Noted");
        h.run_steps(3);
        typed(&mut h, " better");
        assert_eq!(h.state().views[0].session.comments.panel.editing.as_ref().map(|e| e.2.as_str()), Some("Noted better"));
        if escape {
            support::input::one_frame(&mut h, [key(Key::Escape, Modifiers::NONE)]);
            h.run_steps(3);
        } else {
            let other = h.query_all_by(|n| n.label().is_some_and(|l| l.contains("Boxed")) && !n.is_hidden()).next().expect("the other card");
            let p = other.rect().center();
            click(&mut h, p);
        }
        assert!(has(&h, "Noted better"), "escape {escape}: {:?}", texts(&h));
        assert!(h.state().views[0].session.comments.panel.editing.is_none());
    }
}

#[test]
fn a_pop_up_keeps_its_text_and_its_reply() {
    let field = |h: &App, text: &str| {
        let found = h.query_all_by(|n| n.role() == Role::MultilineTextInput && n.value().as_deref() == Some(text) && !n.is_hidden()).next();
        found.map(|n| n.rect().right_center() - egui::vec2(4.0, 0.0))
    };
    let mut h = app_on(fixture(true), |_| {});
    let p = field(&h, "Noted").expect("the pop-up's text");
    click(&mut h, p);
    typed(&mut h, " well");
    support::input::one_frame(&mut h, [key(Key::Escape, Modifiers::NONE)]);
    h.run_steps(4);
    assert!(has(&h, "Noted well"), "Escape saves the text: {:?}", texts(&h));

    let reply = h.query_all_by(|n| n.role() == Role::Button && n.label().as_deref() == Some("Reply") && !n.is_hidden()).next();
    let p = reply.expect("the pop-up's Reply").rect().center();
    click(&mut h, p);
    let p = field(&h, "").or_else(|| h.query_all_by(|n| n.placeholder() == Some("Reply")).next().map(|n| n.rect().center())).expect("the reply box");
    click(&mut h, p);
    typed(&mut h, "An answer");
    support::input::one_frame(&mut h, [key(Key::Escape, Modifiers::NONE)]);
    h.run_steps(4);
    assert!(field(&h, "An answer").is_some(), "Escape leaves the reply in its box");
    // Its window closed and opened again.
    let page = h.state().views[0].page_screen_rect(0).expect("on screen");
    let close = h.query_all_by_label("Close").map(|n| n.rect().center()).find(|c| page.contains(*c)).expect("the window's ×");
    click(&mut h, close);
    assert!(field(&h, "An answer").is_none(), "the window closed");
    let ctx = h.ctx.clone();
    assert!(h.state_mut().apply_edit(&ctx, Edit::SetAnnotationPopup { page: 0, index: 1, rect: None, open: Some(true) }));
    h.run_steps(4);
    assert!(field(&h, "An answer").is_some(), "the reply is still there");
}

/// The posts nobody pressed Post for are said in a live region.
#[test]
fn a_screen_reader_hears_the_post() {
    let mut h = app(|_| {});
    note_card(&mut h, "Heard");
    h.event(key(Key::Escape, Modifiers::NONE));
    let mut heard = false;
    for _ in 0..6 {
        h.run_steps(1);
        heard |=
            h.query_all_by(|n| n.label().as_deref() == Some("Comment posted") || n.value().as_deref() == Some("Comment posted")).next().is_some();
    }
    assert!(heard);
}

/// The Comments panel's editor and a pop-up's boxes keep their typing under a dialog, a command and another tab, and
/// closing the document asks about it.
#[test]
fn the_panel_and_pop_ups_keep_typing_until_closing_asks() {
    for popup in [false, true] {
        for route in ["app.preferences", "view.zoom.in", "view.read_mode", "tab", "close"] {
            let mut h = app_on(fixture(popup), |app| app.set_option(&egui::Context::default(), "panel", "comments").unwrap());
            if popup {
                let of = |n: &egui_kittest::kittest::AccessKitNode<'_>| n.role() == Role::MultilineTextInput && n.value().as_deref() == Some("Noted");
                let p = h.query_all_by(of).next().expect("the pop-up's text").rect().right_center() - egui::vec2(4.0, 0.0);
                click(&mut h, p);
            } else {
                h.state_mut().views[0].session.comments.select_only(NOTED);
                h.run_steps(2);
                let id = pdfcraft_ui_egui::comments::thread_id(NOTED.0, NOTED.1);
                h.state_mut().views[0].session.comments.panel.edit(id, 0, "Noted");
                h.run_steps(3);
            }
            typed(&mut h, " down");
            let ctx = h.ctx.clone();
            match route {
                "close" => {
                    // Ctrl+W, which in a text field takes the last word away.
                    h.ctx.set_os(egui::os::OperatingSystem::Nix);
                    h.event(key(Key::W, Modifiers::CTRL | Modifiers::COMMAND));
                    h.run_steps(4);
                    assert_eq!(h.state().views.len(), 1, "pop-up {popup}: the tab stays");
                    assert!(support::dialog_open(&h), "pop-up {popup}: closing asks");
                }
                "tab" => {
                    h.state_mut().open_bytes(&ctx, "other.pdf", None, fixture(false)).unwrap();
                    h.run_steps(4);
                    h.state_mut().active = Some(0);
                }
                command => support::fire_menu(&mut h, command),
            }
            h.run_steps(5);
            let editing = h.state().views[0].session.comments.panel.editing.as_ref().is_some_and(|e| e.2 == "Noted down");
            let shown = h.query_all_by(|n| n.value().as_deref() == Some("Noted down")).next().is_some();
            assert!(has(&h, "Noted down") || editing || shown, "pop-up {popup}, {route}: {:?}", texts(&h));
        }
    }
}
