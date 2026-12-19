//! The drawing tools (Rectangle, Oval, Line, Arrow, polygon, Draw) hand back to Select after one shape unless the
//! quick bar's "Keep tool selected" pin is on, as Note and Text box already do; while a pinned drawing tool stays,
//! a press on an existing comment's outline or handle takes hold of it instead of drawing over it.

use egui::{Pos2, pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use pdfcraft_ui_egui::{PdfCraftApp, QuickTool, comments::CommentTool};

// Contributor-original blank page: no document assets or fonts are needed.
const PDF: &[u8] = b"%PDF-1.7
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] >> endobj
xref
0 4
0000000000 65535 f\r
0000000009 00000 n\r
0000000058 00000 n\r
0000000115 00000 n\r
trailer << /Size 4 /Root 1 0 R >>
startxref
186
%%EOF";

fn harness(tool: CommentTool, pinned: bool) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).with_step_dt(1.0 / 60.0).build_eframe(move |cc| {
        crate::support::install_runtime(&cc.egui_ctx);
        {
            let mut app = crate::control::new_app();
            app.set_option(&egui::Context::default(), "language", "en").unwrap();
            app.set_option(&egui::Context::default(), "author", "Tester").unwrap();
            app.open_bytes(&egui::Context::default(), "shapes.pdf", None, PDF.to_vec()).unwrap();
            app.set_option(&egui::Context::default(), "left", "closed").unwrap();
            app.set_option(&egui::Context::default(), "zoom", "200").unwrap();
            app.comment_prefs.pinned = pinned;
            app.quick_tool = QuickTool::Comment(tool);
            app
        }
    });
    crate::support::wait_until(&mut h, "the blank page", |app| app.views[0].page_screen_rect(0).is_some() && !app.render_pending());
    h
}

/// A point on the page in PDF user space, on screen.
fn at(h: &Harness<'static, PdfCraftApp>, x: f32, y: f32) -> Pos2 {
    let r = h.state().views[0].page_screen_rect(0).expect("the page on screen");
    pos2(r.left() + x / 300.0 * r.width(), r.top() + (200.0 - y) / 200.0 * r.height())
}

fn drag(h: &mut Harness<'static, PdfCraftApp>, from: (f32, f32), to: (f32, f32)) {
    let (from, to) = (at(h, from.0, from.1), at(h, to.0, to.1));
    h.hover_at(from);
    h.run_steps(1);
    h.drag_at(from);
    h.run_steps(1);
    for k in 1..=6 {
        h.hover_at(from + (to - from) * (k as f32 / 6.0));
        h.run_steps(1);
    }
    h.drop_at(to);
    h.run_steps(4);
}

fn click(h: &mut Harness<'static, PdfCraftApp>, p: (f32, f32)) {
    let p = at(h, p.0, p.1);
    h.hover_at(p);
    h.run_steps(1);
    h.drag_at(p);
    h.run_steps(1);
    h.drop_at(p);
    h.run_steps(3);
}

fn count(h: &Harness<'static, PdfCraftApp>) -> usize {
    let s = h.state();
    s.session.get(s.views[0].id).expect("the document").info.annotations.len()
}

/// The box of the comment at index 0, in user space.
fn rect(h: &Harness<'static, PdfCraftApp>) -> [f32; 4] {
    let s = h.state();
    s.session.get(s.views[0].id).expect("the document").info.annotations[0].rect
}

fn cursor_over(h: &mut Harness<'static, PdfCraftApp>, p: (f32, f32)) -> egui::CursorIcon {
    let p = at(h, p.0, p.1);
    h.hover_at(p);
    h.run_steps(2);
    h.output().platform_output.cursor_icon
}

/// One shape with `tool`, its strokes inside the box from (60, 60) to (140, 140) with an edge along x = 60.
fn draw_one(h: &mut Harness<'static, PdfCraftApp>, tool: CommentTool) {
    match tool {
        CommentTool::Polygon | CommentTool::PolyLine => {
            click(h, (60.0, 60.0));
            click(h, (60.0, 140.0));
            click(h, (140.0, 140.0));
            h.key_press(egui::Key::Enter);
            h.run_steps(4);
        }
        CommentTool::Line | CommentTool::Arrow | CommentTool::Ink => drag(h, (60.0, 60.0), (60.0, 140.0)),
        _ => drag(h, (60.0, 140.0), (140.0, 60.0)),
    }
}

/// A point on the drawn shape's stroke that is none of its handles (corners, edge middles, ends).
fn on_stroke(tool: CommentTool) -> (f32, f32) {
    match tool {
        // On the circle of radius 40 about (100, 100), at 135°.
        CommentTool::Oval => (71.7, 128.3),
        _ => (60.0, 85.0),
    }
}

const DRAWING_TOOLS: [CommentTool; 7] =
    [CommentTool::Rectangle, CommentTool::Oval, CommentTool::Line, CommentTool::Arrow, CommentTool::Ink, CommentTool::Polygon, CommentTool::PolyLine];

/// With the pin off, one finished shape hands the tool back to Select with the new shape selected, so the next
/// press on it moves it rather than drawing a second one.
#[test]
fn one_shape_hands_back_to_select_with_the_shape_selected() {
    let _gpu = crate::gpu();
    for tool in DRAWING_TOOLS {
        let mut h = harness(tool, false);
        draw_one(&mut h, tool);
        crate::support::wait_until(&mut h, "the drawn shape", |app| app.session.get(app.views[0].id).unwrap().info.annotations.len() == 1);
        assert_eq!(h.state().quick_tool, QuickTool::Select, "{tool:?}: one shape hands back to Select");
        assert_eq!(h.state().views[0].session.comments.selection(), vec![(0, 0)], "{tool:?}: the new shape is selected");
        assert!(h.query_by_label("Back to the Select tool. The new comment is selected").is_some(), "{tool:?}: the hand-back is announced");
        assert!(
            h.query_all_by_label("Select").any(|n| n.accesskit_node().toggled() == Some(egui::accesskit::Toggled::True)),
            "{tool:?}: the toolbar shows Select as the tool in use"
        );

        let before = rect(&h);
        let from = on_stroke(tool);
        drag(&mut h, from, (from.0 + 60.0, from.1 - 30.0));
        assert_eq!(count(&h), 1, "{tool:?}: the press on the shape drew nothing new");
        let after = rect(&h);
        assert!(after[0] > before[0] + 20.0 && after[1] < before[1] - 10.0, "{tool:?}: the shape moved with the drag: {before:?} -> {after:?}");
    }
}

/// With the pin on, the tool stays after each shape.
#[test]
fn the_pin_keeps_the_drawing_tool() {
    let _gpu = crate::gpu();
    for tool in DRAWING_TOOLS {
        let mut h = harness(tool, true);
        draw_one(&mut h, tool);
        crate::support::wait_until(&mut h, "the drawn shape", |app| app.session.get(app.views[0].id).unwrap().info.annotations.len() == 1);
        assert_eq!(h.state().quick_tool, QuickTool::Comment(tool), "{tool:?}: the pinned tool stays");
        if matches!(tool, CommentTool::Polygon | CommentTool::PolyLine) {
            for p in [(180.0, 40.0), (260.0, 40.0), (260.0, 160.0)] {
                click(&mut h, p);
            }
            h.key_press(egui::Key::Enter);
            h.run_steps(4);
        } else {
            drag(&mut h, (180.0, 40.0), (260.0, 160.0));
        }
        crate::support::wait_until(&mut h, "the second shape", |app| app.session.get(app.views[0].id).unwrap().info.annotations.len() == 2);
        assert_eq!(h.state().quick_tool, QuickTool::Comment(tool), "{tool:?}: the pinned tool stays after the second shape");
    }
}

/// While a pinned drawing tool stays, a press on an existing comment's outline moves it and the cursor over it
/// says so; a press on empty page draws.
#[test]
fn a_pinned_drawing_tool_grabs_the_comment_under_the_press() {
    let _gpu = crate::gpu();
    for tool in DRAWING_TOOLS.into_iter().filter(|t| *t != CommentTool::Ink) {
        let mut h = harness(tool, true);
        draw_one(&mut h, tool);
        crate::support::wait_until(&mut h, "the drawn shape", |app| app.session.get(app.views[0].id).unwrap().info.annotations.len() == 1);
        let from = on_stroke(tool);
        assert_eq!(cursor_over(&mut h, from), egui::CursorIcon::Move, "{tool:?}: the cursor over the shape offers to move it");
        assert_ne!(cursor_over(&mut h, (240.0, 40.0)), egui::CursorIcon::Move, "{tool:?}: empty page keeps the drawing cursor");

        let before = rect(&h);
        drag(&mut h, from, (from.0 + 60.0, from.1 - 30.0));
        assert_eq!(count(&h), 1, "{tool:?}: the press on the shape drew nothing new");
        let after = rect(&h);
        assert!(after[0] > before[0] + 20.0 && after[1] < before[1] - 10.0, "{tool:?}: the shape moved with the drag: {before:?} -> {after:?}");
        assert_eq!(h.state().quick_tool, QuickTool::Comment(tool), "{tool:?}: moving a comment keeps the pinned tool");
    }
}

/// With a pinned Rectangle, a press inside an earlier rectangle away from its outline still draws: boxes nest. A
/// press on a handle of the selected rectangle resizes it.
#[test]
fn a_pinned_rectangle_draws_inside_a_rectangle_and_resizes_from_its_handle() {
    let _gpu = crate::gpu();
    let mut h = harness(CommentTool::Rectangle, true);
    draw_one(&mut h, CommentTool::Rectangle);
    crate::support::wait_until(&mut h, "the drawn shape", |app| app.session.get(app.views[0].id).unwrap().info.annotations.len() == 1);
    assert_ne!(cursor_over(&mut h, (100.0, 100.0)), egui::CursorIcon::Move, "inside the box the tool draws");
    let corner = (140.0, 60.0);
    assert_ne!(cursor_over(&mut h, corner), egui::CursorIcon::Crosshair, "the corner handle shows a resize cursor");

    let before = rect(&h);
    drag(&mut h, corner, (170.0, 30.0));
    assert_eq!(count(&h), 1, "the handle press drew nothing new");
    let after = rect(&h);
    assert!(after[2] > before[2] + 15.0 && (after[0] - before[0]).abs() < 2.0, "the corner resized the box: {before:?} -> {after:?}");

    drag(&mut h, (90.0, 120.0), (120.0, 90.0));
    crate::support::wait_until(&mut h, "the nested rectangle", |app| app.session.get(app.views[0].id).unwrap().info.annotations.len() == 2);
}

/// A pinned Draw tool writes across its own strokes: a stroke begun on an earlier one is a new stroke.
#[test]
fn a_pinned_pen_draws_across_an_earlier_stroke() {
    let _gpu = crate::gpu();
    let mut h = harness(CommentTool::Ink, true);
    draw_one(&mut h, CommentTool::Ink);
    crate::support::wait_until(&mut h, "the first stroke", |app| app.session.get(app.views[0].id).unwrap().info.annotations.len() == 1);
    drag(&mut h, on_stroke(CommentTool::Ink), (120.0, 85.0));
    crate::support::wait_until(&mut h, "the crossing stroke", |app| app.session.get(app.views[0].id).unwrap().info.annotations.len() == 2);
}
