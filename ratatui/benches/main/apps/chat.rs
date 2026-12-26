//! A conversation of 400 messages in which the user scrolls back.
//!
//! ```text
//!  Assistant                                                                     ║
//!  はい。日本語は単語の間に空白を入れないので、行に収まらない文は文字と文字の間で║
//!  折り返されます。全角文字は二桁分の幅を使うため、一文字ずつ幅を調べる必要があり║
//!  、英語の文章より処理が重くなります。                                          ║
//!                                                                                ║
//!  You                                                                           ║
//!  And emoji? 👩‍💻👍🏽                                                               ║
//!                                                                                ║
//!  Assistant                                                                     ║
//!  Yes ✅ Most take up two columns 🚀, and some are made of several characters,  ║
//!  such as 👩‍💻 or 👍🏽, so they have to be measured as a whole 📏. Terminals don't  █
//!  always agree on how wide they are ⚠️, which can shift the rest of the line.   ║
//!                                                                                ▼
//! ┌──────────────────────────────────────────────────────────────────────────────┐
//! │>                                                                             │
//! └──────────────────────────────────────────────────────────────────────────────┘
//! ```
//!
//! Finding the visible lines means wrapping every message above them, for each frame. It shows the
//! cost of wrapping, and of text that is off screen. Some messages are in Japanese or have emoji,
//! because ASCII text often has a faster path.
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, StatefulWidget, Widget, Wrap,
};

const MESSAGE_COUNT: usize = 400;
/// The messages, one per line, from the user and the assistant in turn.
const MESSAGES: &str = include_str!("chat.txt");

pub fn render(step: usize, area: Rect, buf: &mut Buffer) {
    let [conversation, input] = area.layout(&Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(3),
    ]));
    // Near the end at 200 columns, where the conversation is about 1,330 lines long.
    let scroll = 1280 - step % 100;

    let messages = MESSAGES.lines().cycle().take(MESSAGE_COUNT);
    let lines = messages.enumerate().flat_map(|(i, message)| {
        let name = if i % 2 == 0 {
            "You".cyan().bold()
        } else {
            "Assistant".magenta().bold()
        };
        [name.into(), highlight_code(message), Line::default()]
    });
    Paragraph::new(lines.collect::<Vec<_>>())
        .wrap(Wrap { trim: false })
        .scroll((scroll, 0))
        .render(conversation.inner(Margin::new(1, 0)), buf);

    let mut scrollbar_state = ScrollbarState::new(1330).position(scroll);
    Scrollbar::new(ScrollbarOrientation::VerticalRight).render(
        conversation,
        buf,
        &mut scrollbar_state,
    );
    Paragraph::new("> ")
        .block(Block::bordered())
        .render(input, buf);
}

/// Colors the parts of a message that are between backticks.
fn highlight_code(message: &str) -> Line<'_> {
    let styles = [Style::new(), Style::new().yellow()].into_iter().cycle();
    let parts = message.split('`').zip(styles);
    parts
        .map(|(part, style)| Span::styled(part, style))
        .collect()
}
