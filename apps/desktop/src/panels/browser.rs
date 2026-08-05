use gpui::{prelude::*, Context, Window};

use super::centered_panel;
use crate::theme::ActiveTheme;

pub(crate) struct Browser;

impl Render for Browser {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let colors = window.theme().colors;

        centered_panel("Browser")
            .w_1_4()
            .h_full()
            .border_r_1()
            .border_color(colors.sidebar_border)
            .bg(colors.sidebar)
            .text_color(colors.sidebar_foreground)
    }
}
