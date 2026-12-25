//! A log that follows its end, so every row moves up by one.
//!
//! ```text
//! 12:00:40 INFO GET /api/v1/users/4821/sessions 200 in 12ms
//! 12:00:41 INFO connection pool: 14 active, 6 idle, 0 waiting
//! 12:00:42 WARN retrying upstream request to billing.internal:8443 after timeout (
//! 12:00:43 INFO cache miss for key user:4821:preferences
//! 12:00:44 INFO job reindex-search finished: 18204 documents in 3.2s, 0 errors, ne
//!
//! 12:00:40 INFO ✓ déploiement terminé en 12 ms
//! 12:00:41 INFO 用户 4821 登录成功，会话已创建
//! 12:00:42 WARN → nouvelle tentative vers billing.internal:8443 (2/5)…
//! 12:00:43 INFO キャッシュに見つかりません: user:4821:preferences
//! 12:00:44 INFO 🚀  reindex-search finished — 18204 documents, 0 errors
//! ```
//!
//! Scrolling changes most of the text on the screen, although it's plain text. It shows the cost of
//! long spans, from rendering to output. The Unicode version is there because ASCII text often has
//! a faster path, which hides what other text costs.
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

pub const ASCII: &str = include_str!("log.txt");
pub const UNICODE: &str = include_str!("log_unicode.txt");

pub fn render(step: usize, area: Rect, buf: &mut Buffer) {
    Paragraph::new(lines(ASCII, step, area.height)).render(area, buf);
}

/// Like [`render`], but no message is plain ASCII.
pub fn render_unicode(step: usize, area: Rect, buf: &mut Buffer) {
    Paragraph::new(lines(UNICODE, step, area.height)).render(area, buf);
}

/// Log entries with a time, a colored level and a message, starting at entry `step`.
pub fn lines(messages: &'static str, step: usize, height: u16) -> Vec<Line<'static>> {
    let line = |(i, message): (usize, &'static str)| {
        let level = if i.is_multiple_of(7) {
            " WARN ".yellow()
        } else {
            " INFO ".green()
        };
        Line::from(vec![
            format!("12:{:02}:{:02}", i / 60 % 60, i % 60).dark_gray(),
            level,
            Span::raw(message),
        ])
    };
    let messages = messages
        .lines()
        .cycle()
        .skip(step % messages.lines().count());
    (step..)
        .zip(messages)
        .take(height.into())
        .map(line)
        .collect()
}
