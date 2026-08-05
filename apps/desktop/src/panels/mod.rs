use gpui::{div, prelude::*, Div, SharedString};

mod browser;
mod inspector;
mod preview;
mod timeline;

pub(crate) use browser::Browser;
pub(crate) use inspector::Inspector;
pub(crate) use preview::Preview;
pub(crate) use timeline::Timeline;

/// A flex container that centers its label both horizontally and vertically.
///
/// Every panel renders the same centered-label skeleton and only differs in
/// its sizing, borders, and theme colors, so that shared shell lives here and
/// each panel decorates the returned `Div` with its own styling.
fn centered_panel(label: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .child(label.into())
}
