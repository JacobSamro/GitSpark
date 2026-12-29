//! Custom window chrome for Windows and Linux.
//!
//! GitHub Desktop puts the application menu inside the window's title strip:
//! `File Edit View Repository Branch Help` share one row with the window
//! controls. GPUI's Windows backend does not paint `App::set_menus` natively,
//! so the menu bar is rendered here from the same `OwnedMenu` list and the
//! title bar becomes a real custom frame on Windows.
//!
//! macOS keeps its system menu bar and traffic lights; this module is not
//! mounted there.

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, AppContext as _, ClickEvent, Context, Corner, DismissEvent, Entity, Focusable,
    InteractiveElement, IntoElement, MouseButton, OwnedMenu, OwnedMenuItem, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Subscription, Window, WindowControlArea,
    anchored, deferred, div, px,
};
use gpui_component::menu::PopupMenu;
use gpui_component::{Icon, IconName, h_flex};

use super::theme;

/// Height of the GitHub Desktop-style menu strip on Windows/Linux.
///
/// GitHub Desktop's `--win32-title-bar-height` is 28px; the repository tabs
/// keep their own row below it.
pub const MENU_BAR_HEIGHT: f32 = 28.0;

/// Width of one custom window-control button. Mirrors GitHub Desktop's
/// 45px Windows controls closely enough at our 28px bar height.
const WINDOW_CONTROL_WIDTH: f32 = 45.0;

/// The in-window menu bar, built from the menus registered through
/// `App::set_menus`.
pub struct MenuBar {
    menus: Vec<Entity<Menu>>,
    selected_ix: Option<usize>,
}

impl MenuBar {
    pub fn new(cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            let menu_bar = cx.entity();
            let menus = cx
                .get_menus()
                .unwrap_or_default()
                .iter()
                .enumerate()
                .map(|(ix, menu)| Menu::new(ix, menu, menu_bar.clone(), cx))
                .collect();
            Self {
                menus,
                selected_ix: None,
            }
        })
    }

    fn set_selected_index(&mut self, ix: Option<usize>, cx: &mut Context<Self>) {
        self.selected_ix = ix;
        cx.notify();
    }

    fn has_activated_menu(&self) -> bool {
        self.selected_ix.is_some()
    }
}

impl Render for MenuBar {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .id("app-menu-bar")
            .h_full()
            .items_center()
            .gap(px(2.0 * theme::zoom()))
            .children(self.menus.clone())
    }
}

/// One top-level menu. The dropdown is created lazily when the menu opens,
/// then cached and focused the way `gpui-component::menu::AppMenuBar` does.
struct Menu {
    menu_bar: Entity<MenuBar>,
    ix: usize,
    name: SharedString,
    items: Vec<OwnedMenuItem>,
    popup_menu: Option<Entity<PopupMenu>>,
    _subscription: Option<Subscription>,
}

impl Menu {
    fn new(ix: usize, menu: &OwnedMenu, menu_bar: Entity<MenuBar>, cx: &mut App) -> Entity<Self> {
        let name = menu.name.clone();
        let items = menu.items.clone();
        cx.new(|_| Self {
            menu_bar,
            ix,
            name,
            items,
            popup_menu: None,
            _subscription: None,
        })
    }

    fn build_popup_menu(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<PopupMenu> {
        let popup_menu = match self.popup_menu.as_ref() {
            None => {
                let items = self.items.clone();
                let popup_menu = PopupMenu::build(window, cx, |menu, window, cx| {
                    let menu =
                        menu.when_some(window.focused(cx), |this, handle| this.action_context(handle));
                    with_items(menu, items.clone(), window, cx)
                });
                popup_menu.read(cx).focus_handle(cx).focus(window);
                self._subscription =
                    Some(cx.subscribe_in(&popup_menu, window, Self::handle_dismiss));
                self.popup_menu = Some(popup_menu.clone());
                popup_menu
            }
            Some(menu) => menu.clone(),
        };
        popup_menu
    }

    fn handle_dismiss(
        &mut self,
        _: &Entity<PopupMenu>,
        _: &DismissEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self._subscription.take();
        self.popup_menu.take();
        self.menu_bar.update(cx, |state, cx| {
            state.set_selected_index(None, cx);
        });
        // Keep the window focused after the popup releases it.
        let _ = window;
    }

    fn handle_trigger_click(
        &mut self,
        _: &ClickEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_selected = self.menu_bar.read(cx).selected_ix == Some(self.ix);
        let new_ix = if is_selected { None } else { Some(self.ix) };
        self.menu_bar.update(cx, |state, cx| {
            state.set_selected_index(new_ix, cx);
        });
    }

    fn handle_hover(&mut self, hovered: &bool, _window: &mut Window, cx: &mut Context<Self>) {
        if !*hovered {
            return;
        }
        if !self.menu_bar.read(cx).has_activated_menu() {
            return;
        }
        self.menu_bar.update(cx, |state, cx| {
            state.set_selected_index(Some(self.ix), cx);
        });
    }
}

impl Render for Menu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_selected = self.menu_bar.read(cx).selected_ix == Some(self.ix);
        div()
            .id(SharedString::from(format!("titlebar-menu-{}", self.ix)))
            .relative()
            .h_full()
            .child(
                div()
                    .id(SharedString::from(format!("titlebar-menu-button-{}", self.ix)))
                    .h_full()
                    .px(px(10.0 * theme::zoom()))
                    .flex()
                    .items_center()
                    .rounded(theme::z(theme::CORNER_RADIUS_SM))
                    .cursor_pointer()
                    .text_size(theme::z(theme::FONT_SIZE_BODY))
                    .text_color(theme::toolbar_text())
                    .bg(if is_selected {
                        theme::toolbar_hover_bg()
                    } else {
                        gpui::transparent_black()
                    })
                    .hover(|style| style.bg(theme::toolbar_hover_bg()))
                    .on_mouse_down(MouseButton::Left, |_, window, cx| {
                        // Stop the caption drag from swallowing the click.
                        window.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_click(cx.listener(Self::handle_trigger_click))
                    .child(self.name.clone()),
            )
            .on_hover(cx.listener(Self::handle_hover))
            .when(is_selected, |this| {
                this.child(deferred(
                    anchored()
                        .anchor(Corner::TopLeft)
                        .snap_to_window_with_margin(px(8.0))
                        .child(
                            div()
                                .size_full()
                                .occlude()
                                .top_1()
                                .child(self.build_popup_menu(window, cx)),
                        ),
                ))
            })
    }
}

/// Convert GPUI's owned menu description into the popup menu items.
///
/// The enabled/disabled distinction lives in the action: `install_native_menus`
/// uses `MenuDisabled` for a greyed-out entry. Items with an OS action are left
/// to their regular action handlers; on Windows/Linux the Edit menu registers
/// equivalent actions that synthesize the platform shortcut instead.
fn with_items(
    mut menu: PopupMenu,
    items: Vec<OwnedMenuItem>,
    _window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    for item in items {
        match item {
            OwnedMenuItem::Action { name, action, .. } => {
                let disabled = action.partial_eq(&crate::MenuDisabled);
                menu = menu.menu_with_disabled(name, action.boxed_clone(), disabled);
            }
            OwnedMenuItem::Separator => {
                menu = menu.separator();
            }
            OwnedMenuItem::Submenu(submenu) => {
                let sub_items = submenu.items.clone();
                menu = menu.submenu(submenu.name, _window, cx, move |menu, window, cx| {
                    with_items(menu, sub_items.clone(), window, cx)
                });
            }
            OwnedMenuItem::SystemMenu(_) => {}
        }
    }
    menu
}

/// The full top strip: menu bar, drag area, update indicator and, on Windows,
/// custom window controls.
pub fn render_menu_row(
    menu_bar: Entity<MenuBar>,
    update_indicator: AnyElement,
    window: &Window,
    _cx: &mut Context<crate::ui::app::GitSparkApp>,
) -> gpui::Div {
    let mut row = h_flex()
        .w_full()
        .h(theme::z(MENU_BAR_HEIGHT))
        .flex_shrink_0()
        .items_center()
        .bg(theme::titlebar_bg())
        .border_b_1()
        .border_color(theme::titlebar_border())
        .child(div().flex_none().h_full().child(menu_bar));

    #[cfg(target_os = "windows")]
    {
        row = row.child(
            div()
                .id("titlebar-drag-region")
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag),
        );
    }
    #[cfg(not(target_os = "windows"))]
    {
        row = row.child(div().flex_1().h_full());
    }

    row = row.child(update_indicator);

    #[cfg(target_os = "windows")]
    {
        row = row.child(render_window_controls(window));
    }

    row
}

/// Windows needs its own minimize / maximize / close buttons now that the
/// system title bar is hidden. Windows handles the clicks through the caption
/// hit test; these only draw and reserve the hit areas.
#[cfg(target_os = "windows")]
fn render_window_controls(window: &Window) -> gpui::Stateful<gpui::Div> {
    let maximize_icon = if window.is_maximized() {
        IconName::WindowRestore
    } else {
        IconName::WindowMaximize
    };

    h_flex()
        .id("window-controls")
        .flex_none()
        .h_full()
        .items_center()
        .child(window_control(
            "window-control-minimize",
            IconName::WindowMinimize,
            WindowControlArea::Min,
            false,
        ))
        .child(window_control(
            "window-control-maximize",
            maximize_icon,
            WindowControlArea::Max,
            false,
        ))
        .child(window_control(
            "window-control-close",
            IconName::WindowClose,
            WindowControlArea::Close,
            true,
        ))
}

#[cfg(target_os = "windows")]
fn window_control(
    id: &'static str,
    icon: IconName,
    area: WindowControlArea,
    close: bool,
) -> gpui::Stateful<gpui::Div> {
    let hover_bg = if close {
        theme::danger()
    } else {
        theme::toolbar_hover_bg()
    };
    let hover_fg = if close {
        gpui::white()
    } else {
        theme::toolbar_text()
    };
    let active_bg = if close {
        theme::danger_hover()
    } else {
        theme::surface_bg_alt()
    };

    div()
        .id(id)
        .w(theme::z(WINDOW_CONTROL_WIDTH))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .window_control_area(area)
        .cursor_pointer()
        .text_color(theme::toolbar_text())
        .hover(move |style| style.bg(hover_bg).text_color(hover_fg))
        .active(move |style| style.bg(active_bg))
        .child(Icon::new(icon).size(theme::z(11.0)))
}
