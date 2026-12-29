//! Bind gpui-component's global `Theme` to GitSpark's token family.
//!
//! Stock `gpui-component` widgets (menus, radios, switches, buttons) read their
//! colours from this global. `Theme::change` only knows Light/Dark, so without
//! this bridge a GitHub Desktop-family light window would draw stock widgets
//! from the default light palette while our own chrome is dark.

use gpui::{App, px};
use gpui_component::Theme;

/// Copy the active token family into gpui-component's colour set.
pub fn sync(cx: &mut App) {
    let theme = Theme::global_mut(cx);
    theme.background = super::theme::bg();
    theme.foreground = super::theme::text_main();
    theme.border = super::theme::border();
    theme.muted = super::theme::surface_bg();
    theme.muted_foreground = super::theme::text_muted();

    // Menus: hover/selected fill and the popover surface.
    theme.accent = super::theme::hover_bg();
    theme.accent_foreground = super::theme::text_main();
    theme.popover = super::theme::overlay_bg();
    theme.popover_foreground = super::theme::text_main();

    // Lists.
    theme.list = super::theme::bg();
    theme.list_hover = super::theme::list_hover_bg();
    theme.list_active = super::theme::selected_bg();
    theme.list_active_border = super::theme::accent();

    // Form controls.
    theme.input = super::theme::border();
    theme.primary = super::theme::accent();
    theme.primary_foreground = super::theme::commit_button_text();
    theme.primary_hover = super::theme::commit_button_hover_bg();
    theme.primary_active = super::theme::accent_muted();
    theme.secondary = super::theme::surface_bg();
    theme.secondary_hover = super::theme::hover_bg();
    theme.secondary_active = super::theme::surface_bg_alt();
    theme.secondary_foreground = super::theme::text_main();
    theme.danger = super::theme::danger();
    theme.danger_foreground = gpui::white();
    theme.ring = super::theme::accent();

    theme.radius = px(super::theme::CORNER_RADIUS * super::theme::zoom());
}
