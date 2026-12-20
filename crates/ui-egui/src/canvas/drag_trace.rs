//! Test builds only: with `PDFCRAFT_DRAG_TRACE=1` in the environment, one line per frame about the
//! comment being dragged, appended to `pdfcraft-drag-trace.log` in the home folder. Geometry,
//! states and counters only: no file names, no comment text.

use std::io::Write;
use std::sync::{Mutex, OnceLock};

use craft::pages::ui::PageRevision;
use craft::ui::primitives::textures::TextureState;
use pdfcraft_engine::Edit;

use super::comment_cover::{CommentCover, CoverCx};
use crate::comments::change_edit;

type Out = Mutex<std::io::BufWriter<std::fs::File>>;

static OUT: OnceLock<Option<Out>> = OnceLock::new();

fn out() -> Option<&'static Out> {
    OUT.get_or_init(|| {
        if std::env::var_os("PDFCRAFT_DRAG_TRACE").is_none_or(|v| v != "1") {
            return None;
        }
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
        let path = std::path::Path::new(&home).join("pdfcraft-drag-trace.log");
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path).ok()?;
        let _ = writeln!(file, "# pdfcraft drag trace: frame time_ms pointer buttons | drag | comment box and frame box | page picture | cursor of the frame before | preview");
        Some(Mutex::new(std::io::BufWriter::new(file)))
    })
    .as_ref()
}

fn rect(r: [f32; 4]) -> String {
    format!("[{:.1},{:.1},{:.1},{:.1}]", r[0], r[1], r[2], r[3])
}

/// A move, resize or reshape in a few words; any other edit as `other`.
fn edit(e: &Edit) -> String {
    match e {
        Edit::MoveAnnotation { page, index, dx, dy } => format!("move({page},{index} by {dx:.1},{dy:.1})"),
        Edit::ResizeAnnotation { page, index, rect: r } => format!("resize({page},{index} to [{:.1},{:.1},{:.1},{:.1}])", r[0], r[1], r[2], r[3]),
        Edit::ReshapeAnnotation { page, index, points } => format!("reshape({page},{index} {} points)", points.len()),
        Edit::Batch { edits, .. } => edits.first().map_or_else(|| "batch()".to_owned(), |e| format!("batch({})", edit(e))),
        _ => "other".to_owned(),
    }
}

fn target(e: &Edit) -> Option<(usize, usize)> {
    match e {
        Edit::MoveAnnotation { page, index, .. } | Edit::ResizeAnnotation { page, index, .. } | Edit::ReshapeAnnotation { page, index, .. } => {
            Some((*page, *index))
        }
        Edit::Batch { edits, .. } => edits.first().and_then(target),
        _ => None,
    }
}

/// Where `e` puts a comment whose box is `r`: what its frame is drawn at.
fn framed(r: [f32; 4], e: &Edit) -> String {
    match e {
        Edit::MoveAnnotation { dx, dy, .. } => {
            let (dx, dy) = (*dx as f32, *dy as f32);
            rect([r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy])
        }
        Edit::ResizeAnnotation { rect: n, .. } => rect(n.map(|v| v as f32)),
        Edit::Batch { edits, .. } => edits.first().map_or_else(|| rect(r), |e| framed(r, e)),
        _ => format!("{}+points", rect(r)),
    }
}

/// One frame's line.
pub(crate) fn frame(ctx: &egui::Context, cx: &CoverCx<'_>, cover: &CommentCover) {
    let Some(out) = out() else { return };
    let (doc, comments, pending, map, pages, revision) = (cx.doc, cx.comments, cx.pending, cx.map, cx.pages, cx.revision);
    let n = ctx.cumulative_pass_nr();
    let (t, pos, primary, secondary) = ctx.input(|i| (i.time, i.pointer.latest_pos(), i.pointer.primary_down(), i.pointer.secondary_down()));
    let pointer = pos.map_or_else(|| "-".to_owned(), |p| format!("{:.1},{:.1}", p.x, p.y));
    let buttons = format!("{}{}", if primary { "L" } else { "-" }, if secondary { "R" } else { "-" });
    let in_flight = comments.tool.in_flight();
    let live = in_flight.as_ref().and_then(|e| change_edit(e, map, &doc.info));
    let released = comments.released.as_ref().filter(|_| pending.is_some()).and_then(|e| change_edit(e, map, &doc.info));
    let drag = match (&in_flight, &live, &released, pending) {
        (Some(_), Some(e), ..) => format!("dragging {}", edit(e)),
        (Some(e), None, ..) => format!("dragging {} (no edit)", kind(e)),
        (None, _, Some(e), _) => format!("released {}", edit(e)),
        (None, _, None, Some(e)) => format!("pending {}", edit(e)),
        _ => "idle".to_owned(),
    };
    let key = live.as_ref().or(released.as_ref()).and_then(target).or_else(|| pending.and_then(target)).or_else(|| comments.primary());
    let model = key.and_then(|(page, index)| doc.info.annotations.iter().find(|a| (a.page, a.index) == (page, index)).map(|a| a.rect));
    let shown_frame = match (model, live.as_ref().or(released.as_ref())) {
        (Some(r), Some(e)) => framed(r, e),
        (Some(r), None) => rect(r),
        _ => "-".to_owned(),
    };
    let comment = match (key, model) {
        (Some((page, index)), Some(r)) => format!("comment {page},{index} model {} frame {shown_frame}", rect(r)),
        _ => "no comment".to_owned(),
    };
    let picture = key.and_then(|(page, _)| pages.iter().find(|p| p.page == page)).map_or_else(
        || "page off screen".to_owned(),
        |p| {
            let state = match &p.picture {
                TextureState::Ready(_) => "ready",
                TextureState::Loading { stand_in: Some(_), .. } => "loading(stand-in)",
                TextureState::Loading { .. } => "loading",
                _ => "missing",
            };
            let rev = |r: PageRevision| format!("{}/{}", r.document, r.page);
            format!("picture {state} shows {} current {}", p.picture_revision.map_or_else(|| "-".to_owned(), rev), rev(revision(p.page)))
        },
    );
    // The cursor the last pass settled on: the runtime settles this pass's once the pass has ended.
    let cursor = match craft::ui::runtime::cursor::current(ctx) {
        Some(craft::behavior::Cursor::System(icon)) => format!("{icon:?}"),
        Some(_) => "painted".to_owned(),
        None => "Default".to_owned(),
    };
    let line = format!("{n} {:.0} {pointer} {buttons} | {drag} | {comment} | {picture} | last {cursor} | {}", t * 1000.0, cover.trace());
    if let Ok(mut w) = out.lock() {
        let _ = writeln!(w, "{line}");
        let _ = w.flush();
    }
}

fn kind(e: &craft::review::AnnotationEdit) -> &'static str {
    match e {
        craft::review::AnnotationEdit::Move { .. } => "move",
        craft::review::AnnotationEdit::Resize { .. } => "resize",
        craft::review::AnnotationEdit::Reshape { .. } => "reshape",
        _ => "other",
    }
}
