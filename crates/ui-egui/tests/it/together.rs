//! The drag preview of a comment, the shape tools' hand-back, the reach of a comment's handles and the card that is
//! posted by the next edit, together: each has tests of its own, and these are of what one does to another.

use egui::{Event, Pos2, Rect, Vec2, pos2, vec2};
use egui_kittest::Harness;
use pdfcraft_engine::{BorderShape, Edit, NewAnnotation, Shape, Style, rect_quad};
use pdfcraft_ui_egui::comments::{CommentTool, Composer, ComposerKind};
use pdfcraft_ui_egui::{PdfCraftApp, QuickTool};

use crate::support;

type App = Harness<'static, PdfCraftApp>;
type Jobs = std::sync::Arc<craft::host::ManualJobs>;

/// One empty page of 300 by 200 points.
const PAGE: &[u8] = b"%PDF-1.7
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] >> endobj
trailer << /Root 1 0 R >>
%%EOF";

/// The app on [`PAGE`], whose jobs (the page renders among them) wait until the test runs them, as a page that takes
/// seconds to draw holds its picture back.
fn held() -> (App, Jobs) {
    let (app, jobs) = crate::control::app_with_manual_jobs();
    (opened(app, &jobs), jobs)
}

/// Holds every job but the ones for the page under a comment, which run at once: the drag preview is ready while the
/// page's own redraw is still on its way, as on a page that takes seconds to draw.
struct SlowPage(Jobs);

impl craft::host::Jobs for SlowPage {
    fn spawn(&self, name: &str, job: Box<dyn FnOnce() + Send>) {
        if name.contains("comment-cover") { job() } else { self.0.spawn(name, job) }
    }
}

fn slow_page() -> (App, Jobs) {
    let jobs = Jobs::default();
    let host = craft::host::Host::builder(crate::control::info()).jobs(std::sync::Arc::new(SlowPage(jobs.clone()))).build();
    (opened(crate::control::app_on(host), &jobs), jobs)
}

fn opened(app: PdfCraftApp, jobs: &Jobs) -> App {
    let mut h = Harness::builder().with_size(vec2(1400.0, 900.0)).build_eframe(move |cc| {
        support::install_runtime(&cc.egui_ctx);
        let mut app = app;
        let ctx = egui::Context::default();
        app.set_option(&ctx, "language", "en").unwrap();
        app.open_bytes(&ctx, "page.pdf", None, PAGE.to_vec()).unwrap();
        app.set_option(&ctx, "left", "closed").unwrap();
        app.set_option(&ctx, "author", "Tester").unwrap();
        app.set_option(&ctx, "zoom", "200").unwrap();
        app
    });
    h.set_render_cursor(false);
    h.run_steps(4);
    support::settle_held(&mut h, jobs);
    h
}

fn at(h: &App, x: f32, y: f32) -> Pos2 {
    let r = h.state().views[0].page_screen_rect(0).expect("the page on screen");
    pos2(r.left() + x / 300.0 * r.width(), r.top() + (200.0 - y) / 200.0 * r.height())
}

fn red(p: [u8; 4]) -> bool {
    p[0] > 180 && p[1] < 90 && p[2] < 90
}

/// The box around the red pixels on screen.
fn red_box(h: &mut App) -> Option<Rect> {
    let img = h.render().unwrap();
    let dots = img.enumerate_pixels().filter(|(_, _, p)| red(p.0));
    dots.map(|(x, y, _)| Rect::from_min_size(pos2(x as f32, y as f32), Vec2::splat(1.0))).reduce(|a, b| a.union(b))
}

/// How far a shape painted from its points, its line's middle on its box, may be from the page's own drawing of it.
const HALF_STROKE: f32 = 8.0;

fn assert_box(h: &mut App, to: Rect, within: f32, what: &str) {
    let at = red_box(h);
    let near = at.is_some_and(|a| (a.min - to.min).length() <= within && (a.max - to.max).length() <= within);
    assert!(near, "{what}: the shape is drawn at {at:?}, it went to {to:?}");
}

/// The red shape is at `to` in this frame and the ones after it while the page's redraw is held back, then once it is in.
fn stays_at(h: &mut App, jobs: &Jobs, to: Rect, within: f32, what: &str) {
    for f in 0..6 {
        h.step();
        assert_box(h, to, within, &format!("{what}, frame {f}"));
    }
    support::settle_held(h, jobs);
    assert_box(h, to, within, &format!("{what}, the page drawn again"));
}

/// Presses at `from`, moves the pointer to `to` in a few frames and lets go there, in no frame of its own.
fn drag(h: &mut App, from: Pos2, to: Pos2) {
    h.hover_at(from);
    h.step();
    h.drag_at(from);
    h.step();
    for k in 1..=6 {
        h.hover_at(from + (to - from) * (k as f32 / 6.0));
        h.step();
    }
    h.drop_at(to);
}

/// Adds a filled red rectangle, the page drawn with it.
fn add_red(h: &mut App, jobs: &Jobs, rect: [f64; 4]) {
    let style = Style {
        color: [1.0, 0.0, 0.0],
        opacity: 1.0,
        width: 2.0,
        fill: Some([1.0, 0.0, 0.0]),
        fill_opacity: None,
        text_opacity: None,
        border_color: None,
        border_shape: BorderShape::Rectangle,
    };
    let ctx = h.ctx.clone();
    let new = NewAnnotation { page: 0, shape: Shape::Rectangle { rect }, style, contents: String::new(), author: "Tester".into() };
    assert!(h.state_mut().apply_edit(&ctx, Edit::AddAnnotation(new)));
    h.state_mut().views[0].session.comments.clear_selection();
    support::settle_held(h, jobs);
}

/// Opens a note's card at the page's right with `text` typed in it.
fn typed_card(h: &mut App, text: &str) {
    let card = Composer { page: 0, at: [250.0, 180.0], kind: ComposerKind::Note, text: text.into(), focus: true };
    h.state_mut().views[0].session.comments.composer = Some(card);
    h.run_steps(3);
}

fn annotations(h: &App) -> Vec<pdfcraft_render::Annotation> {
    let app = h.state();
    app.session.get(app.views[0].id).unwrap().info.annotations.iter().filter(|a| a.subtype != "Popup").cloned().collect()
}

/// The box of the red rectangle, in user space.
fn square(h: &App) -> [f32; 4] {
    annotations(h).iter().find(|a| a.subtype == "Square").expect("the rectangle").rect
}

fn notes(h: &App) -> usize {
    annotations(h).iter().filter(|a| a.contents.as_deref() == Some("typed")).count()
}

fn undo(h: &mut App) {
    let ctx = h.ctx.clone();
    h.state_mut().undo(&ctx);
    h.run_steps(3);
}

/// Letting go of a comment also posts the card left open with typing, as an undo step of its own, before the change is
/// applied. In every frame until the page is drawn again the comment is where it went, and Undo takes back the change
/// alone, then the note.
#[test]
fn a_comment_dropped_while_a_typed_card_is_open_stays_and_is_undone_by_itself() {
    let _gpu = crate::gpu();
    for resize in [false, true] {
        let what = if resize { "resized" } else { "moved" };
        let (mut h, jobs) = held();
        add_red(&mut h, &jobs, [30.0, 120.0, 90.0, 160.0]);
        let was = red_box(&mut h).expect("the comment");
        // Selected and rested on, as a hand does before it takes it.
        drag(&mut h, was.center(), was.center());
        for _ in 0..3 {
            h.run_steps(1);
            jobs.run_all();
        }
        support::settle_held(&mut h, &jobs);
        typed_card(&mut h, "typed");
        let (before, count) = (square(&h), annotations(&h).len());
        assert_eq!(notes(&h), 0);
        let by = vec2(40.0, 60.0);
        let press = if resize { was.right_bottom() - vec2(1.0, 1.0) } else { was.center() };
        drag(&mut h, press, press + by);
        let to = if resize { Rect::from_min_max(was.min, was.max + by) } else { was.translate(by) };
        stays_at(&mut h, &jobs, to, 2.0, what);
        assert_eq!(notes(&h), 1, "{what}: the card is posted");
        assert_ne!(square(&h), before, "{what}: the change is applied");

        undo(&mut h);
        support::settle_held(&mut h, &jobs);
        assert_eq!((square(&h), notes(&h)), (before, 1), "{what}: the first Undo takes back the change only");
        assert_box(&mut h, was, 2.0, &format!("{what}, undone"));
        undo(&mut h);
        support::settle_held(&mut h, &jobs);
        assert_eq!((annotations(&h).len(), notes(&h)), (count, 0), "{what}: the second takes back the note");
        assert_box(&mut h, was, 2.0, &format!("{what}, undone twice"));
    }
}

/// A shape drawn while a typed card is open: the card goes in first, and the shape shows in every frame, is the one
/// selected, hands back to Select and is undone by itself.
#[test]
fn a_shape_drawn_while_a_typed_card_is_open_shows_and_hands_back() {
    let _gpu = crate::gpu();
    let (mut h, jobs) = held();
    typed_card(&mut h, "typed");
    h.state_mut().quick_tool = QuickTool::Comment(CommentTool::Rectangle);
    // Choosing the tool leaves the card, which posts it; another typed after that is still open for the drawing.
    h.run_steps(3);
    typed_card(&mut h, "typed");
    assert_eq!(notes(&h), 1);
    let (from, to) = (at(&h, 40.0, 140.0), at(&h, 100.0, 90.0));
    drag(&mut h, from, to);
    stays_at(&mut h, &jobs, Rect::from_two_pos(from, to), HALF_STROKE, "drawn");
    assert_eq!(notes(&h), 2, "the card is posted");
    assert_eq!(h.state().quick_tool, QuickTool::Select);
    let shape = annotations(&h).iter().find(|a| a.subtype == "Square").expect("the rectangle").index;
    assert_eq!(h.state().views[0].session.comments.primary(), Some((0, shape)), "the new shape is selected");
    undo(&mut h);
    assert_eq!((annotations(&h).iter().filter(|a| a.subtype == "Square").count(), notes(&h)), (0, 2));
    undo(&mut h);
    assert_eq!(notes(&h), 1);
}

/// A comment moved, and another one added before the page is drawn again: the moved one doesn't go back to where it was.
#[test]
fn a_moved_comment_stays_where_it_went_when_another_is_added() {
    let _gpu = crate::gpu();
    let (mut h, jobs) = held();
    add_red(&mut h, &jobs, [30.0, 120.0, 70.0, 160.0]);
    let was = red_box(&mut h).expect("the comment");
    h.hover_at(was.center());
    for _ in 0..3 {
        h.run_steps(1);
        jobs.run_all();
    }
    let by = vec2(60.0, 80.0);
    drag(&mut h, was.center(), was.center() + by);
    h.run_steps(2);
    let mut style = h.state().comment_prefs.style(CommentTool::Rectangle);
    style.color = [0.0, 0.0, 1.0];
    let shape = Shape::Rectangle { rect: [200.0, 100.0, 240.0, 140.0] };
    let ctx = h.ctx.clone();
    let new = NewAnnotation { page: 0, shape, style, contents: String::new(), author: "Tester".into() };
    assert!(h.state_mut().apply_edit(&ctx, Edit::AddAnnotation(new)));
    stays_at(&mut h, &jobs, was.translate(by), 2.0, "another comment added");
}

/// A shape just drawn, dragged by its line or resized by its corner before its page is drawn with it, also with a typed
/// card open: it shows once, where it goes, in every frame, whether or not the page under it was ready for the drag.
#[test]
fn a_shape_taken_right_after_it_is_drawn_shows_once() {
    let _gpu = crate::gpu();
    for (ready, card, resize) in [(false, false, false), (true, false, false), (false, true, false), (true, true, false), (true, false, true)] {
        let what = format!("ready {ready}, card {card}, resize {resize}");
        let (mut h, jobs) = if ready { slow_page() } else { held() };
        h.state_mut().quick_tool = QuickTool::Comment(CommentTool::Rectangle);
        h.run_steps(2);
        let (from, to) = (at(&h, 40.0, 140.0), at(&h, 100.0, 90.0));
        drag(&mut h, from, to);
        h.run_steps(3);
        assert_eq!(h.state().quick_tool, QuickTool::Select);
        let press = if resize { to } else { at(&h, 40.0, 125.0) };
        h.hover_at(press);
        h.run_steps(3);
        if card {
            typed_card(&mut h, "typed");
        }
        let was = Rect::from_two_pos(from, to);
        // Resized smaller, so an outline left at the old size shows.
        let by = if resize { vec2(-70.0, -50.0) } else { vec2(120.0, 60.0) };
        let goes = |part: Vec2| if resize { Rect::from_min_max(was.min, was.max + part) } else { was.translate(part) };
        h.drag_at(press);
        h.step();
        for k in 1..=6 {
            let part = by * (k as f32 / 6.0);
            h.hover_at(press + part);
            h.step();
            assert_box(&mut h, goes(part), HALF_STROKE, &format!("{what}, drag step {k}"));
        }
        h.drop_at(press + by);
        stays_at(&mut h, &jobs, goes(by), HALF_STROKE, &what);
        assert_eq!(notes(&h), usize::from(card), "{what}: the card is posted");
    }
}

/// A redaction takes out of the file what is typed in the card of a new note or text box on the redacted place, and in
/// the card editing a comment there, saved in the same pass or after it.
#[test]
fn a_redaction_with_a_typed_card_open_leaves_none_of_its_text_in_the_file() {
    for kind in [ComposerKind::Note, ComposerKind::TextBox { size: None }, ComposerKind::Edit(0)] {
        for at_once in [true, false] {
            let (mut h, jobs) = held();
            let ctx = h.ctx.clone();
            if kind == ComposerKind::Edit(0) {
                add_red(&mut h, &jobs, [30.0, 120.0, 90.0, 160.0]);
            }
            h.state_mut().views[0].session.comments.composer =
                Some(Composer { page: 0, at: [40.0, 150.0], kind: kind.clone(), text: String::new(), focus: true });
            h.run_steps(3);
            h.event(Event::Text("Zebrafish".into()));
            h.run_steps(2);
            let typed = h.state().views[0].session.comments.composer.as_ref().map(|c| c.text.clone());
            assert_eq!(typed.as_deref(), Some("Zebrafish"), "{kind:?}");
            let shape = Shape::Redact { quads: vec![rect_quad([10.0, 60.0, 290.0, 195.0])], overlay: String::new(), look: Default::default() };
            let mark = NewAnnotation { page: 0, style: Style::default_for(&shape), shape, contents: String::new(), author: String::new() };
            for edit in [Edit::AddAnnotation(mark), Edit::ApplyRedactions { pages: None }] {
                assert!(h.state_mut().apply_edit(&ctx, edit));
            }
            if !at_once {
                h.run_steps(3);
            }
            let app = h.state();
            let saved = app.session.save_bytes(app.views[0].id).unwrap().to_vec();
            let utf16: Vec<u8> = "Zebrafish".encode_utf16().flat_map(u16::to_be_bytes).collect();
            let holds = |text: &[u8]| saved.windows(text.len()).any(|w| w == text);
            assert!(!holds(b"Zebrafish") && !holds(&utf16), "{kind:?}, at once {at_once}");
            assert_eq!(saved.windows(5).filter(|w| w == b"%%EOF").count(), 1, "{kind:?}: no earlier revision is kept");
            assert!(annotations(&h).iter().all(|a| a.contents.as_deref() != Some("Zebrafish")), "{kind:?}, at once {at_once}");
        }
    }
}
