use std::cell::Cell;

use crossterm::event::KeyCode;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

use crate::key_hint;
use crate::render::renderable::Renderable;
use crate::wrapping::RtOptions;
use crate::wrapping::adaptive_wrap_lines;

/// Widget that displays pending steers plus follow-up inputs held while a turn is in progress.
///
/// The widget renders pending steers first, then rejected steers that will be
/// resubmitted at end of turn, then ordinary queued user messages. Pending
/// steers explain that they will be submitted after the next tool/result
/// boundary unless the user invokes the interrupt binding to send them
/// immediately. The edit hint at the bottom only appears when there are actual
/// queued user inputs to pop back into the composer. Because some terminals
/// intercept certain modifier-key combinations, the displayed binding is
/// configurable via [`set_edit_binding`](Self::set_edit_binding).
pub(crate) struct PendingInputPreview {
    painted_steer_hint: Cell<bool>,
    pub pending_steers: Vec<String>,
    pub rejected_steers: Vec<String>,
    pub queued_messages: Vec<String>,
    /// Key combination rendered in the hint line.  Defaults to Alt+Up but may
    /// be overridden for terminals where that chord is unavailable.
    pub(super) edit_binding: Option<key_hint::ShortcutHint>,
    /// Key combination rendered for immediately interrupting and sending steers.
    interrupt_binding: Option<key_hint::ShortcutHint>,
}

enum QuestionPresence {
    Absent,
    Present,
}

const PREVIEW_LINE_LIMIT: usize = 3;

impl PendingInputPreview {
    pub(crate) fn new() -> Self {
        Self {
            painted_steer_hint: Cell::new(false),
            pending_steers: Vec::new(),
            rejected_steers: Vec::new(),
            queued_messages: Vec::new(),
            edit_binding: Some(key_hint::alt(KeyCode::Up).into()),
            interrupt_binding: Some(key_hint::plain(KeyCode::Esc).into()),
        }
    }

    /// Replace the keybinding shown in the hint line at the bottom of the
    /// queued-messages list.  The caller is responsible for also wiring the
    /// corresponding key event handler.
    pub(crate) fn set_edit_binding(&mut self, binding: Option<key_hint::ShortcutHint>) {
        self.edit_binding = binding;
    }

    pub(crate) fn set_interrupt_binding(&mut self, binding: Option<key_hint::ShortcutHint>) {
        self.interrupt_binding = binding;
    }

    fn push_truncated_preview_lines(
        lines: &mut Vec<Line<'static>>,
        wrapped: Vec<Line<'static>>,
        overflow_line: Line<'static>,
    ) {
        let wrapped_len = wrapped.len();
        lines.extend(wrapped.into_iter().take(PREVIEW_LINE_LIMIT));
        if wrapped_len > PREVIEW_LINE_LIMIT {
            lines.push(overflow_line);
        }
    }

    fn push_section_header(lines: &mut Vec<Line<'static>>, width: u16, header: Line<'static>) {
        let mut spans = vec!["• ".dim()];
        spans.extend(header.spans);
        lines.extend(adaptive_wrap_lines(
            std::iter::once(Line::from(spans)),
            RtOptions::new(width as usize).subsequent_indent(Line::from("  ".dim())),
        ));
    }

    fn layout(
        &self,
        width: u16,
        questions: QuestionPresence,
    ) -> (Box<dyn Renderable>, Option<usize>) {
        let has_questions = matches!(questions, QuestionPresence::Present);
        if (self.pending_steers.is_empty()
            && self.rejected_steers.is_empty()
            && self.queued_messages.is_empty()
            && !has_questions)
            || width < 4
        {
            return (Box::new(()), None);
        }

        let mut lines = vec![];
        let mut hint_height = None;

        if !self.pending_steers.is_empty() {
            let mut header = vec!["Messages to be submitted after next tool call".into()];
            if let Some(interrupt_binding) = self.interrupt_binding {
                header.extend(vec![
                    " (press ".dim(),
                    interrupt_binding.into(),
                    " to interrupt and send immediately)".dim(),
                ]);
            }
            Self::push_section_header(&mut lines, width, Line::from(header));
            hint_height = self.interrupt_binding.map(|_| lines.len());

            for steer in &self.pending_steers {
                let wrapped = adaptive_wrap_lines(
                    steer
                        .lines()
                        .take(PREVIEW_LINE_LIMIT + 1)
                        .map(|line| Line::from(line.dim())),
                    RtOptions::new(width as usize)
                        .initial_indent(Line::from("  ↳ ".dim()))
                        .subsequent_indent(Line::from("    ")),
                );
                Self::push_truncated_preview_lines(&mut lines, wrapped, Line::from("    …".dim()));
            }
        }

        if !self.rejected_steers.is_empty() {
            if !lines.is_empty() {
                lines.push(Line::from(""));
            }
            Self::push_section_header(
                &mut lines,
                width,
                "Messages to be submitted at end of turn".into(),
            );

            for steer in &self.rejected_steers {
                let wrapped = adaptive_wrap_lines(
                    steer
                        .lines()
                        .take(PREVIEW_LINE_LIMIT + 1)
                        .map(|line| Line::from(line.dim())),
                    RtOptions::new(width as usize)
                        .initial_indent(Line::from("  ↳ ".dim()))
                        .subsequent_indent(Line::from("    ")),
                );
                Self::push_truncated_preview_lines(&mut lines, wrapped, Line::from("    …".dim()));
            }
        }

        if !self.queued_messages.is_empty() || has_questions {
            if !lines.is_empty() {
                lines.push(Line::from(""));
            }
            Self::push_section_header(&mut lines, width, "Queued follow-up inputs".into());

            for message in &self.queued_messages {
                let wrapped = adaptive_wrap_lines(
                    message
                        .lines()
                        .take(PREVIEW_LINE_LIMIT + 1)
                        .map(|line| Line::from(line.dim().italic())),
                    RtOptions::new(width as usize)
                        .initial_indent(Line::from("  ↳ ".dim()))
                        .subsequent_indent(Line::from("    ")),
                );
                Self::push_truncated_preview_lines(
                    &mut lines,
                    wrapped,
                    Line::from("    …".dim().italic()),
                );
            }
        }

        if !self.queued_messages.is_empty()
            && !has_questions
            && let Some(edit_binding) = self.edit_binding
        {
            lines.push(
                Line::from(vec![
                    "    ".into(),
                    edit_binding.into(),
                    " edit last queued message".into(),
                ])
                .dim(),
            );
        }

        (Paragraph::new(lines).into(), hint_height)
    }

    fn render_preview(&self, area: Rect, buf: &mut Buffer, questions: QuestionPresence) {
        let (renderable, hint_height) = self.layout(area.width, questions);
        renderable.render(area, buf);
        self.painted_steer_hint
            .set(hint_height.is_some_and(|height| height <= usize::from(area.height)));
    }

    pub(crate) fn take_painted_steer_hint(&self) -> bool {
        self.painted_steer_hint.replace(false)
    }
}

impl Renderable for PendingInputPreview {
    fn render(&self, area: Rect, buf: &mut Buffer) {
        if area.is_empty() {
            return;
        }

        self.render_preview(area, buf, QuestionPresence::Absent);
    }

    fn desired_height(&self, width: u16) -> u16 {
        self.layout(width, QuestionPresence::Absent)
            .0
            .desired_height(width)
    }
}

/// Pending questions keep the follow-up group visible and provide its navigation hint.
pub(super) struct PendingInputPreviewContent<'a>(pub(super) &'a PendingInputPreview);

impl Renderable for PendingInputPreviewContent<'_> {
    fn render(&self, area: Rect, buf: &mut Buffer) {
        self.0.render_preview(area, buf, QuestionPresence::Present);
    }

    fn desired_height(&self, width: u16) -> u16 {
        self.0
            .layout(width, QuestionPresence::Present)
            .0
            .desired_height(width)
    }
}

#[cfg(test)]
mod tests {
    use super::PendingInputPreview;
    use crate::render::renderable::Renderable;
    use ratatui::buffer::Buffer;
    use ratatui::layout::Rect;

    #[test]
    fn steer_hint_counts_as_painted_only_when_its_header_fits() {
        let mut preview = PendingInputPreview::new();
        preview.pending_steers.push("follow up".into());

        let area = Rect::new(0, 0, 120, 0);
        preview.render(area, &mut Buffer::empty(area));
        assert!(!preview.take_painted_steer_hint());

        let area = Rect::new(0, 0, 120, 1);
        preview.render(area, &mut Buffer::empty(area));
        assert!(preview.take_painted_steer_hint());
    }
}
