use gpui::{prelude::*, Context, Window};

use super::centered_panel;
use crate::theme::ActiveTheme;

pub(crate) struct Inspector;

impl Render for Inspector {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let colors = window.theme().colors;

        centered_panel("Inspector")
            .w_1_4()
            .h_full()
            .border_l_1()
            .border_color(colors.border)
            .bg(colors.card)
            .text_color(colors.card_foreground)
    }
}
