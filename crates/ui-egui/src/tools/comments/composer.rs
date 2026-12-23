use super::bridge::new_comment;
use super::drafts::{self, SetAside};
use super::geometry::{drawn_text_box_rect, page_rotation, text_box_rect};
use super::state::{Composer, ComposerKind, PageCx};
use super::{CommentPrefs, CommentTool, DocInfo, DocView, Edit, LineEnding, Markup, NoteIcon, Rect, Shape};
use craft::review::ui::thread::{CommentComposer, ComposerClose, ComposerDraft};

/// The passes within which a card's field has the focus after the card opens.
const OPENING_PASSES: u64 = 2;

/// The floating composer card (new note, new text box, edit). Returns the edit to apply.
pub(crate) fn composer(ui: &mut egui::Ui, view: &mut DocView, info: &DocInfo, prefs: &CommentPrefs) -> Option<Edit> {
    let c = view.session.comments.composer.as_ref()?;
    let page = c.page;
    // Scrolled away: keep the draft until the page is back.
    let xf = view.page_xform(page)?;
    let cx = PageCx { page, xf: &xf, info, prefs, allowed: true, hidden: false };
    let mut anchor = Some(cx.to_screen(c.at));
    let viewport = view.viewport_rect();
    let typewriter_edit = matches!(c.kind, ComposerKind::Edit(index) if info.annotations.iter().any(|a|
        a.page == page && a.index == index && a.subtype == "FreeText" && a.intent.as_deref() == Some("FreeTextTypeWriter")
    ));
    let button_key = view.session.comments.button_key;
    let c = view.session.comments.composer.as_mut()?;
    let title = match c.kind {
        ComposerKind::Note => "Sticky note",
        ComposerKind::TextNote { .. } => "Add comment",
        ComposerKind::TextBox { .. } => "Text box",
        ComposerKind::Callout { .. } => "Callout",
        ComposerKind::Caret { .. } => "Inserted text",
        ComposerKind::Replace => "Replacement text",
        ComposerKind::Edit(_) => "Edit comment",
    };
    // Its comment scrolled out of the document: keep the draft until it is back, rather than
    // pushing the card into the window over the mode bar and toolbar (#4021). An edited comment
    // that is only partly scrolled away keeps its card, at the nearest point inside the document.
    if let Some(at) = anchor
        && !viewport.contains(at)
    {
        let part_visible = matches!(c.kind, ComposerKind::Edit(index) if edited_in_view(&cx, index, viewport));
        if part_visible {
            anchor = Some(at.clamp(viewport.min, viewport.max));
        } else {
            return None;
        }
    }
    let hint = match c.kind {
        ComposerKind::TextBox { .. } | ComposerKind::Callout { .. } => tl!("Type text"),
        ComposerKind::Caret { .. } => tl!("Text to insert"),
        ComposerKind::Replace => tl!("Replacement text"),
        _ => tl!("Add a comment"),
    };
    let pass = ui.ctx().cumulative_pass_nr();
    let (shown_at, opened_at) = view.session.comments.card_shown;
    let opened_at = if pass > shown_at.saturating_add(1) { pass } else { opened_at };
    view.session.comments.card_shown = (pass, opened_at);
    let draft = match c.kind {
        ComposerKind::Edit(_) if typewriter_edit => ComposerDraft::EditVerbatim,
        ComposerKind::Edit(_) => ComposerDraft::Edit,
        // A new comment's field selects its text as it opens and takes the focus, and the next key would replace what was
        // typed before the card left the screen (another tab, a scroll). An edit's field puts the caret after the text,
        // so the card comes back as one for the passes that takes.
        _ if !c.text.trim().is_empty() && pass <= opened_at.saturating_add(OPENING_PASSES) => ComposerDraft::EditVerbatim,
        _ => ComposerDraft::New,
    };
    // The card empties its text however it closes, and does not say how it closed: Cancel discards what was typed, while
    // Escape, a command or a dialog opening over it does not.
    let typed = c.text.clone();
    let pressed_before = pressed(ui.ctx(), button_key);
    let output = CommentComposer::new(anchor, &mut c.text)
        .header(tl!(title), &prefs.author)
        .hint(hint)
        .draft_kind(draft)
        .close(ComposerClose::OnPostOrCancel)
        // The card keeps one size, so its Post button stays inside it near the bottom of the page.
        .fixed_rows()
        .show(ui);
    if output.cancelled {
        c.text = typed;
        // One of the card's own buttons was pressed and nothing was posted: that was Cancel.
        let cancel = pressed(ui.ctx(), button_key) > pressed_before;
        if !cancel && drafts::typed_text(c, info).is_some() {
            view.session.comments.post_drafts = true;
        } else {
            view.session.comments.composer = None;
        }
        return None;
    }
    let text = output.posted?;
    let card = SetAside { card: view.session.comments.composer.take()?, replace: view.session.comments.replace.take() };
    let edit = post(&card, text, info, prefs)?;
    view.session.comments.tool_done |= !matches!(card.card.kind, ComposerKind::Edit(_));
    Some(edit)
}

/// The widgets pressed in this pass, by pointer, key or screen reader, that are drawn so far.
fn pressed(ctx: &egui::Context, button_key: Option<u64>) -> usize {
    let mut ids: Vec<egui::Id> = ctx.viewport(|v| v.interact_widgets.clicked).into_iter().collect();
    let by_key = button_key.is_some_and(|at| ctx.cumulative_frame_nr().saturating_sub(at) <= 2);
    if by_key && !ctx.text_edit_focused() {
        ids.extend(ctx.memory(|m| m.focused()));
    }
    let drawn: Vec<egui::Id> = ctx.viewport(|v| v.this_pass.widgets.layers().flat_map(|(_, rects)| rects.iter().map(|w| w.id)).collect());
    ctx.input(|i| drawn.into_iter().filter(|id| ids.contains(id) || i.has_accesskit_action_request(*id, egui::accesskit::Action::Click)).count())
}

/// The edit that posts `text` from a card; `None` when what it was for is gone.
pub(super) fn post(from: &SetAside, text: String, info: &DocInfo, prefs: &CommentPrefs) -> Option<Edit> {
    let Composer { page, at, kind, .. } = &from.card;
    let (page, at) = (*page, *at);
    match kind {
        ComposerKind::Edit(index) => {
            let index = *index;
            info.annotations.iter().any(|a| a.page == page && a.index == index).then_some(Edit::SetAnnotationContents { page, index, text })
        }
        ComposerKind::Note => Some(new_comment(page, prefs, CommentTool::Note, Shape::Note { at, icon: NoteIcon::Comment }, text)),
        ComposerKind::TextNote { quads } => {
            Some(new_comment(page, prefs, CommentTool::Highlight, Shape::TextMarkup { kind: Markup::Highlight, quads: quads.clone() }, text))
        }
        ComposerKind::TextBox { size } => {
            let rotation = page_rotation(info, page);
            let border = prefs.style(CommentTool::TextBox).width;
            let font_size = prefs.font_size(CommentTool::TextBox).unwrap_or(12.0);
            let rect = match (*size, info.pages.get(page)) {
                (Some(size), Some(p)) => drawn_text_box_rect(p, at, size, &text, font_size, border),
                _ => text_box_rect(at, &text, font_size, rotation),
            };
            Some(new_comment(page, prefs, CommentTool::TextBox, Shape::TextBox { rect, font_size }, text))
        }
        ComposerKind::Callout { point } => {
            let point = *point;
            // A callout's leader and box stay in user-space axes (its appearance isn't turned).
            let font_size = prefs.font_size(CommentTool::Callout).unwrap_or(10.0);
            let rect = text_box_rect(at, &text, font_size, 0);
            let knee = pdfcraft_engine::callout_knee(rect, point);
            Some(new_comment(page, prefs, CommentTool::Callout, Shape::Callout { rect, knee, point, font_size, ending: LineEnding::OpenArrow }, text))
        }
        ComposerKind::Replace => {
            let quads = from.replace.clone()?;
            Some(Edit::ReplaceText {
                page,
                quads,
                text,
                author: prefs.author.clone(),
                strike: prefs.style(CommentTool::ReplaceText),
                // One proposal, one look: the caret, the group's primary, takes the Replace text
                // tool's style as the strikeout does, so a default saved from either part (Make
                // Current Properties Default) applies to the next proposal as a whole.
                caret: prefs.style(CommentTool::ReplaceText),
            })
        }
        ComposerKind::Caret { size } => {
            let [x, y] = at;
            let half = size / 2.0;
            Some(new_comment(page, prefs, CommentTool::Caret, Shape::Caret { rect: [x - half, y - size, x + half, y] }, text))
        }
    }
}

/// Whether comment `index` on the composer's page is at least partly inside `viewport`, as drawn.
pub(crate) fn edited_in_view(cx: &PageCx<'_>, index: usize, viewport: Rect) -> bool {
    cx.info.annotations.iter().any(|a| a.page == cx.page && a.index == index && viewport.intersects(cx.screen_rect(a)))
}
