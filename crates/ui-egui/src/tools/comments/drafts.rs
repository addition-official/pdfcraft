//! Comment typing the document does not have yet: the card over the page, and the boxes of the Comments panel and of the
//! notes' pop-ups. Only Cancel discards it. However else a box closes or is replaced, what it holds is posted, or kept
//! in the box.

use craft::review::ui::CommentsPanelState;
use craft::ui::runtime::access::{Politeness, announce};
use pdfcraft_engine::DocId;

use super::bridge::{self, new_comment};
use super::composer::post;
use super::state::{CommentView, Composer, ComposerKind};
use super::{Annotation, CommentPrefs, CommentTool, DocInfo, Edit, NoteIcon, Shape};
use crate::{PdfCraftApp, QuickTool};

/// A card with typed text, off the screen until it is posted, with the words it replaces (`CommentView::replace`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SetAside {
    pub card: Composer,
    pub replace: Option<Vec<[f64; 8]>>,
}

/// The open card as it was first seen.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct CardSeen {
    page: usize,
    at: [f64; 2],
    kind: ComposerKind,
    tool: QuickTool,
    text: String,
}

fn annotation(info: &DocInfo, page: usize, index: usize) -> Option<&Annotation> {
    info.annotations.iter().find(|a| a.page == page && a.index == index)
}

/// What posting `card` would add to the document, as its Post button writes it; `None` for an empty card, and for an
/// edit that changes nothing.
pub(super) fn typed_text(card: &Composer, info: &DocInfo) -> Option<String> {
    let ComposerKind::Edit(index) = card.kind else {
        return Some(card.text.trim_end()).filter(|t| !t.is_empty()).map(str::to_owned);
    };
    let a = annotation(info, card.page, index)?;
    let was = a.contents.as_deref().unwrap_or_default();
    let verbatim = a.subtype == "FreeText" && a.intent.as_deref() == Some("FreeTextTypeWriter");
    let text = if verbatim { card.text.as_str() } else { card.text.trim_end() };
    (card.text != was && text != was).then(|| text.to_owned())
}

/// The edit posting the reply typed in the Comments panel, on the comment whose card holds it.
pub(crate) fn panel_reply(panel: &CommentsPanelState, prefs: &CommentPrefs) -> Option<Edit> {
    let text = panel.reply.trim();
    let (page, index) = bridge::thread_key(panel.selected.lead.filter(|_| !text.is_empty())?);
    Some(Edit::ReplyToAnnotation { page, index, text: text.to_owned(), author: prefs.author.clone() })
}

/// The edit saving `text`, typed over a message in the Comments panel. The panel saves no empty text.
pub(crate) fn panel_edit(info: &DocInfo, (page, index): (usize, usize), text: &str) -> Option<Edit> {
    let was = annotation(info, page, index)?.contents.as_deref().unwrap_or_default();
    let trimmed = text.trim();
    (!trimmed.is_empty() && text != was && trimmed != was).then(|| Edit::SetAnnotationContents { page, index, text: trimmed.to_owned() })
}

/// Tells a screen reader that typing was posted without its Post button.
pub(crate) fn announce_posted(ctx: &egui::Context, edit: &Edit) {
    let said = match edit {
        Edit::SetAnnotationContents { .. } => tl!("Comment saved"),
        Edit::ReplyToAnnotation { .. } => tl!("Reply posted"),
        _ => tl!("Comment posted"),
    };
    announce(ctx, said.to_owned(), Politeness::Polite);
}

impl CommentView {
    /// Whether the open card holds text to post.
    pub(crate) fn card_typed(&self, info: &DocInfo) -> bool {
        self.composer.as_ref().is_some_and(|c| typed_text(c, info).is_some())
    }

    /// Opens `card`. One still holding typing is posted.
    pub(crate) fn open_card(&mut self, card: Composer, info: &DocInfo) {
        self.set_card_aside(info);
        self.composer = Some(card);
    }

    /// Takes a card holding typing off the screen, to be posted at the end of the pass; another stays as it is.
    pub(crate) fn set_card_aside(&mut self, info: &DocInfo) {
        if self.card_typed(info)
            && let Some(card) = self.composer.take()
        {
            self.set_aside.push(SetAside { card, replace: self.replace.take() });
            self.post_drafts = true;
        }
    }

    /// The card's page, or the comment it edits, is no longer where it was (an Undo or a Redo). An edit goes with its
    /// comment when that is found again. Typing with no place of its own left becomes a note's, on the nearest page.
    pub(super) fn rehome_card(&mut self, info: &DocInfo, moved: impl Fn((usize, usize)) -> Option<(usize, usize)>) {
        let Some(mut card) = self.composer.take() else { return };
        let seen = self.card.take().filter(|s| s.of(&card));
        if let ComposerKind::Edit(index) = &mut card.kind
            && let Some(to) = moved((card.page, *index))
        {
            (card.page, *index) = to;
            self.composer = Some(card);
            return;
        }
        let typed = match card.kind {
            ComposerKind::Edit(_) => seen.is_some_and(|s| s.text != card.text),
            _ => !card.text.trim().is_empty(),
        };
        if let Some(last) = info.pages.len().checked_sub(1).filter(|_| typed) {
            self.composer = Some(Composer { page: card.page.min(last), kind: ComposerKind::Note, ..card });
        }
    }

    /// Whether anything typed for a comment is not in the document yet.
    pub(crate) fn has_typing(&self, info: &DocInfo, prefs: &CommentPrefs) -> bool {
        self.popup_typing() || self.card_typed(info) || !self.set_aside.is_empty() || self.panel_edits(info, prefs, 0).next().is_some()
    }

    /// Whether a note's pop-up holds typing. Its text saves as the box loses the focus; a reply waits for its Post.
    pub(crate) fn popup_typing(&self) -> bool {
        self.popup_ids.values().any(|id| self.popup_typed.contains_key(id))
    }

    /// The edits posting what is typed in the Comments panel. A new comment goes on `page`.
    fn panel_edits(&self, info: &DocInfo, prefs: &CommentPrefs, page: usize) -> impl Iterator<Item = Edit> {
        let edit = self.panel.editing.as_ref().and_then(|(thread, message, text)| {
            let key = crate::comments_panel::message_key(info, *thread, *message)?;
            panel_edit(info, key, text)
        });
        let text = self.panel.new_comment.trim();
        let new = info.pages.get(page).filter(|_| !text.is_empty()).map(|p| {
            let at = crate::comments_panel::new_note_at(p);
            new_comment(page, prefs, CommentTool::Note, Shape::Note { at, icon: NoteIcon::Comment }, text.to_owned())
        });
        [edit, panel_reply(&self.panel, prefs), new].into_iter().flatten()
    }

    /// Drops all typing, for a revert the person confirmed.
    pub(crate) fn discard_typing(&mut self) {
        (self.composer, self.replace, self.card) = (None, None, None);
        self.set_aside.clear();
        self.popup_drafts.clear();
        self.popup_typed.clear();
        self.panel.editing = None;
        self.panel.reply.clear();
        self.panel.new_comment.clear();
    }
}

/// Whether `event` types in the box with the focus.
pub(super) fn types(event: &egui::Event) -> bool {
    use egui::{Event, Key};
    matches!(
        event,
        Event::Text(_)
            | Event::Paste(_)
            | Event::Cut
            | Event::Ime(_)
            | Event::Key { key: Key::Backspace | Key::Delete | Key::Enter, pressed: true, .. }
    )
}

/// Whether `event` can close the box or take the focus from it.
fn leaves(event: &egui::Event) -> bool {
    match event {
        egui::Event::PointerButton { pressed, .. } => *pressed,
        egui::Event::Key { key, pressed: true, modifiers, .. } => *key == egui::Key::Escape || modifiers.command || modifiers.ctrl,
        _ => false,
    }
}

impl CardSeen {
    fn of(&self, card: &Composer) -> bool {
        (self.page, self.at, &self.kind) == (card.page, card.at, &card.kind)
    }
}

impl PdfCraftApp {
    /// Posts the cards the pass left: by a click or a drag on the pages, Escape, another card, or a command. So does
    /// choosing another tool. In split view, a card in a tab that is not in use is posted before the document changes
    /// under it.
    pub(crate) fn settle_comment_cards(&mut self, ctx: &egui::Context, active: usize) {
        let tool = self.quick_tool;
        for i in 0..self.views.len() {
            let twin = i != active && self.has_twin(i);
            let Some(view) = self.views.get_mut(i) else { continue };
            let comments = &mut view.session.comments;
            let asked = std::mem::take(&mut comments.post_drafts);
            let Some(info) = self.session.get(view.id).map(|d| &d.info) else { continue };
            let mut tool_changed = false;
            if i == active {
                let seen = comments.card.take();
                comments.card = comments.composer.as_ref().map(|c| match seen.filter(|s| s.of(c)) {
                    Some(seen) => {
                        tool_changed = seen.tool != tool;
                        CardSeen { tool, ..seen }
                    }
                    None => CardSeen { page: c.page, at: c.at, kind: c.kind.clone(), tool, text: c.text.clone() },
                });
            }
            let typed = comments.card_typed(info) || !comments.set_aside.is_empty();
            if !typed || !(asked || tool_changed || twin) {
                continue;
            }
            // What the click that left the card selected stays selected.
            let selected = comments.selection();
            let posted = self.post_comment_cards(ctx, i);
            if let Some(view) = self.views.get_mut(i)
                && tool == QuickTool::Select
                && !selected.is_empty()
            {
                view.session.comments.select_keys(&selected);
            }
            if posted && asked && i == active && !self.comment_prefs.pinned && matches!(self.quick_tool, QuickTool::Comment(_)) {
                self.quick_tool = QuickTool::Select;
            }
        }
    }

    /// Posts the cards of tab `i`, each as one undo step. False when the document refused one (it says why): that card
    /// stays, with its text.
    pub(crate) fn post_comment_cards(&mut self, ctx: &egui::Context, i: usize) -> bool {
        let Some(view) = self.views.get_mut(i) else { return true };
        let id = view.id;
        let Some(info) = self.session.get(id).map(|d| &d.info) else { return true };
        let open = view.session.comments.composer.is_some();
        view.session.comments.set_card_aside(info);
        view.session.comments.post_drafts = false;
        // An empty card opened over the typed one stays open.
        let kept = view.session.comments.composer.take();
        let cards = std::mem::take(&mut view.session.comments.set_aside);
        let mut refused = Vec::new();
        for card in cards {
            let edit = self.session.get(id).and_then(|d| post(&card, typed_text(&card.card, &d.info)?, &d.info, &self.comment_prefs));
            if edit.is_none_or(|edit| !self.apply_posted(ctx, i, edit)) {
                refused.push(card);
            }
        }
        let all = refused.is_empty();
        if let Some(view) = self.views.get_mut(i) {
            let comments = &mut view.session.comments;
            comments.composer = kept;
            if open
                && comments.composer.is_none()
                && let Some(SetAside { card, replace }) = refused.pop()
            {
                (comments.composer, comments.replace) = (Some(card), replace);
            }
            comments.set_aside.splice(0..0, refused);
        }
        all
    }

    /// Posts everything typed for a comment in tab `i` and not posted, before the document is saved or its pages move:
    /// the cards and the Comments panel's boxes. False when the document refused some of it, which stays where it was
    /// typed.
    pub(crate) fn post_comment_typing(&mut self, ctx: &egui::Context, i: usize) -> bool {
        if !self.post_comment_cards(ctx, i) {
            return false;
        }
        let Some(view) = self.views.get(i) else { return true };
        let Some(doc) = self.session.get(view.id) else { return true };
        let edits: Vec<Edit> = view.session.comments.panel_edits(&doc.info, &self.comment_prefs, view.current()).collect();
        for edit in edits {
            let posted = edit.clone();
            if !self.apply_posted(ctx, i, edit) {
                return false;
            }
            let Some(panel) = self.views.get_mut(i).map(|v| &mut v.session.comments.panel) else { return true };
            match posted {
                Edit::SetAnnotationContents { .. } => panel.editing = None,
                Edit::ReplyToAnnotation { .. } => panel.reply.clear(),
                _ => panel.new_comment.clear(),
            }
        }
        true
    }

    /// Whether `view` holds typing for a comment that its document does not have yet.
    pub(crate) fn comment_typing(&self, view: &crate::DocView) -> bool {
        self.session.get(view.id).is_some_and(|d| view.session.comments.has_typing(&d.info, &self.comment_prefs))
    }

    /// On a slow frame the last keys of a comment come together with the click, the Escape or the shortcut after them.
    /// The box closes before it has read them, so what follows them waits for the next frame. Escape in a pop-up leaves
    /// its box as a click elsewhere does: its text is saved, and a reply stays open. The box itself would drop both.
    pub(crate) fn settle_comment_keys(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        raw.events.splice(0..0, std::mem::take(&mut self.held_input));
        let Some(comments) = self.active.and_then(|i| self.views.get_mut(i)).map(|v| &mut v.session.comments) else { return };
        // The runtime takes the key that presses a button out of the input before the card is drawn.
        if raw.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::Enter | egui::Key::Space, pressed: true, .. })) {
            comments.button_key = Some(ctx.cumulative_frame_nr());
        }
        let focused = ctx.memory(|m| m.focused());
        let open = comments.composer.is_some() || comments.popup_typing() || comments.panel.editing.is_some() || !comments.panel.reply.is_empty();
        if !open || focused.is_none() {
            return;
        }
        if let Some(typed) = raw.events.iter().position(types)
            && let Some(after) = raw.events.iter().skip(typed + 1).position(leaves)
        {
            self.held_input = raw.events.split_off(typed + 1 + after);
            ctx.request_repaint();
        }
        // Ctrl+W closes the tab and, in a text field, takes the last word away: the box lets go before it reads the key.
        let closes = |e: &egui::Event| matches!(e, egui::Event::Key { key: egui::Key::W, pressed: true, modifiers, .. } if modifiers.ctrl && modifiers.command);
        if let Some(id) = focused
            && raw.events.iter().any(closes)
        {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        let escape = |e: &egui::Event| matches!(e, egui::Event::Key { key: egui::Key::Escape, pressed: true, .. });
        if let Some(id) = focused
            && raw.events.iter().any(escape)
            && ctx.read_response(id).is_some_and(|r| comments.popup_typed.values().any(|layer| *layer == r.layer_id))
        {
            raw.events.retain(|e| !escape(e));
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
    }

    /// Applies `edit` to tab `i`'s document and says so to a screen reader. In split view the tab in use stays in use,
    /// and the document's other tab catches up.
    fn apply_posted(&mut self, ctx: &egui::Context, i: usize, edit: Edit) -> bool {
        let Some((id, key)) = self.views.get(i).map(|v| (v.id, v.view_key())) else { return false };
        let was = self.active.and_then(|a| self.views.get(a)).map(|v| v.view_key());
        self.active = Some(i);
        let said = edit.clone();
        let applied = self.apply_edit(ctx, edit);
        self.active = was.and_then(|key| self.tab_with_key(key)).or(self.active);
        if applied {
            announce_posted(ctx, &said);
            self.follow_in_other_tabs(ctx, id, key);
        }
        applied
    }

    fn follow_in_other_tabs(&mut self, ctx: &egui::Context, id: DocId, posted_in: u64) {
        let Some(doc) = self.session.get(id) else { return };
        for view in self.views.iter_mut().filter(|v| v.id == id && v.view_key() != posted_in) {
            view.document_changed(ctx, &doc.info);
        }
    }
}
