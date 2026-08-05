use gpui::{prelude::*, Context, Window};

use super::centered_panel;
use crate::theme::ActiveTheme;

pub(crate) struct Timeline;

impl Render for Timeline {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let colors = window.theme().colors;

        centered_panel("Timeline")
            .h_1_3()
            .bg(colors.card)
            .text_color(colors.card_foreground)
    }
}
