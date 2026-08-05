use gpui::{prelude::*, Context, Window};

use super::centered_panel;
use crate::theme::ActiveTheme;

pub(crate) struct Preview;

impl Render for Preview {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let colors = window.theme().colors;

        centered_panel("Preview")
            .w_1_2()
            .h_full()
            .bg(colors.background)
    }
}
