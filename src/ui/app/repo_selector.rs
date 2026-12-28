use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::{Icon, IconName, h_flex, v_flex};

use crate::ui::app::GitSparkApp;
use crate::ui::ids::stable_id_slug;
use crate::ui::kit;
use crate::ui::theme;

pub(super) fn render_repo_selector_panel(
    app: &GitSparkApp,
    repo_filter_focused: bool,
    fill_height: bool,
    cx: &mut Context<GitSparkApp>,
) -> Div {
    let recent_repos = app.settings.recent_repos.clone();
    let current_repo = app
        .repo
        .snapshot
        .as_ref()
        .map(|s| s.repo.name.clone())
        .unwrap_or_default();

    // --- Header: current repo + caret up ---
    //
    // The header sits on the toolbar surface. GitHub Desktop's toolbar stays
    // dark in both arms, so its text must stay light there even though the
    // rest of this panel follows the normal (possibly light) text ramp.
    let (header_fg, header_muted) = if theme::theme_family() == theme::ThemeFamily::GitHubDesktop {
        (theme::toolbar_text(), theme::toolbar_text_muted())
    } else {
        (theme::text_main(), theme::text_muted())
    };
    let _header = h_flex()
        .id("repo-selector-header")
        .w_full()
        .h(theme::z(theme::TOOLBAR_HEIGHT))
        .flex_shrink_0()
        .bg(theme::toolbar_bg())
        .border_b_1()
        .border_color(theme::toolbar_border())
        .px(px(10.0))
        .gap(px(10.0))
        .items_center()
        .cursor_pointer()
        .on_click(cx.listener(|app, _evt, _win, cx| {
            app.nav.show_repo_selector = false;
            cx.notify();
        }))
        // Repo icon
        .child(
            div().flex_shrink_0().child(
                gpui_component::Icon::new(gpui_component::IconName::FolderOpen)
                    .size(px(16.0))
                    .text_color(header_fg),
            ),
        )
        // Text stack
        .child(
            v_flex()
                .flex_1()
                .gap(px(2.0))
                .overflow_hidden()
                .child(
                    div()
                        .text_size(theme::z(theme::FONT_SIZE_SM))
                        .text_color(header_muted)
                        .child("Current Repository"),
                )
                .child(
                    div()
                        .text_size(theme::z(theme::FONT_SIZE))
                        .text_color(header_fg)
                        .font_weight(FontWeight::SEMIBOLD)
                        .overflow_x_hidden()
                        .whitespace_nowrap()
                        .child(current_repo),
                ),
        )
        // Caret up
        .child(
            div().flex_shrink_0().child(
                gpui_component::Icon::new(gpui_component::IconName::ChevronUp)
                    .size(px(10.0))
                    .text_color(header_muted),
            ),
        );

    // --- Filter bar ---
    let filter_bar = kit::filter_bar()
        .child(
            kit::filter_input(
                "repo-filter-input",
                &app.repo_filter_focus,
                &app.filters.repo_filter_text,
                app.repo_filter_cursor,
                repo_filter_focused,
                "Filter",
            )
            .key_context("text-field")
            .on_key_down(cx.listener(GitSparkApp::handle_repo_filter_key)),
        )
        // Add button
        .child(
            h_flex()
                .id("repo-add-btn")
                .flex_shrink_0()
                .h(px(28.0))
                .px(px(12.0))
                .items_center()
                .justify_center()
                .rounded(theme::z(theme::CORNER_RADIUS))
                .bg(theme::overlay_bg())
                .border_1()
                .border_color(theme::surface_bg_alt())
                .cursor_pointer()
                .hover(|s| s.bg(theme::toolbar_hover_bg()))
                .on_click(cx.listener(|app, _evt, win, cx| {
                    app.open_repo_dialog(Some(win), cx);
                }))
                .child(
                    h_flex()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(theme::z(theme::FONT_SIZE))
                                .text_color(theme::text_main())
                                .child("Add"),
                        )
                        .child(
                            Icon::new(IconName::ChevronDown)
                                .size(px(8.0))
                                .text_color(theme::text_muted()),
                        ),
                ),
        );

    // --- Repo list ---
    // Filter repos by search text
    let repo_filter = app.filters.repo_filter_text.to_lowercase();
    let repos_snapshot: Vec<_> = recent_repos
        .iter()
        .filter(|p| {
            repo_filter.is_empty()
                || p.file_name()
                    .map(|n| n.to_string_lossy().to_lowercase().contains(&repo_filter))
                    .unwrap_or(false)
        })
        .cloned()
        .collect();
    let repo_list = if repos_snapshot.is_empty() {
        let empty_message = if repo_filter.is_empty() {
            "No recent repositories"
        } else {
            "Sorry, I can't find that repository"
        };
        div().flex_1().child(
            v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .px(px(14.0))
                .child(
                    div()
                        .text_size(theme::z(12.0))
                        .text_color(theme::text_muted())
                        .text_align(gpui::TextAlign::Center)
                        .child(empty_message),
                ),
        )
    } else {
        let count = repos_snapshot.len();
        div().flex_1().child(
            uniform_list("repo-list", count, {
                let repos = repos_snapshot.clone();
                let current = app
                    .repo
                    .snapshot
                    .as_ref()
                    .map(|s| s.repo.path.clone())
                    .unwrap_or_default();
                let view = cx.entity().clone();
                move |range, _win, _cx| {
                    range
                        .map(|ix| {
                            let repo_path = &repos[ix];
                            let display_name = repo_path
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| repo_path.to_string_lossy().to_string());
                            let is_current =
                                repo_path.to_string_lossy() == current.to_string_lossy();
                            let repo_id = stable_id_slug(&repo_path.to_string_lossy());
                            let path_clone = repo_path.clone();
                            let vh = view.clone();

                            h_flex()
                                .id(SharedString::from(format!("repo-{repo_id}")))
                                .w_full()
                                .h(px(40.0))
                                .px(px(10.0))
                                .items_center()
                                .gap(px(8.0))
                                .cursor_pointer()
                                .hover(|s| s.bg(theme::hover_bg()))
                                .bg(if is_current {
                                    theme::surface_bg_alt()
                                } else {
                                    gpui::transparent_black()
                                })
                                // Repo icon
                                .child(
                                    Icon::new(IconName::FolderClosed)
                                        .size(px(16.0))
                                        .text_color(theme::text_muted()),
                                )
                                // Repo name
                                .child(
                                    div().flex_1().overflow_x_hidden().child(
                                        div()
                                            .text_size(theme::z(theme::FONT_SIZE))
                                            .text_color(theme::text_main())
                                            .whitespace_nowrap()
                                            .child(display_name),
                                    ),
                                )
                                .child(if is_current {
                                    div()
                                        .id(SharedString::from(format!(
                                            "repo-current-indicator-{}",
                                            repo_path.to_string_lossy()
                                        )))
                                        .w(px(7.0))
                                        .h(px(7.0))
                                        .rounded(px(999.0))
                                        .bg(theme::accent())
                                        .into_any_element()
                                } else {
                                    div().w(px(7.0)).h(px(7.0)).into_any_element()
                                })
                                .on_click(move |_evt, _win, cx| {
                                    let p = path_clone.clone();
                                    vh.update(cx, |app, cx| {
                                        // A new tab, not a replacement: this
                                        // list is reached from the tab strip's
                                        // `+`, so picking from it means "also
                                        // open this one".
                                        app.open_repo_in_tab(p, cx);
                                    });
                                })
                                .into_any_element()
                        })
                        .collect()
                }
            })
            .flex_1()
            .with_sizing_behavior(ListSizingBehavior::Infer),
        )
    };

    // --- Section header: "Recent" ---
    let section_header = div().w_full().px(px(10.0)).py(px(8.0)).child(
        div()
            .text_size(theme::z(theme::FONT_SIZE))
            .text_color(theme::text_main())
            .font_weight(FontWeight::BOLD)
            .child("Recent"),
    );

    // --- A dropdown under the tab strip's `+`, not a sidebar takeover ---
    //
    // This used to replace the sidebar, which put the list at the far LEFT of
    // the window while the button that opened it sits at the far right. The
    // panel now hangs directly beneath the control that summons it.
    v_flex()
        .w(px(REPO_SELECTOR_WIDTH))
        .when(fill_height, |style| style.flex_1().min_h_0())
        .when(!fill_height, |style| {
            style.max_h(px(REPO_SELECTOR_MAX_HEIGHT))
        })
        .bg(theme::overlay_bg())
        // Compact dropdowns hang from the toolbar with rounded bottom corners
        // only. GitHub Desktop's full-height foldouts are square.
        .when(!fill_height, |style| {
            style.rounded_b(theme::z(theme::CORNER_RADIUS))
        })
        .border_1()
        .border_color(theme::border())
        .shadow_lg()
        .overflow_hidden()
        .child(filter_bar)
        .child(section_header)
        .child(repo_list)
}

/// Wide enough for a repository name plus enough of its path to tell two
/// checkouts apart.
pub(crate) const REPO_SELECTOR_WIDTH: f32 = 340.0;

/// Caps the drop-down so a long history of repositories cannot run off the
/// bottom of the window; the list scrolls inside it.
pub(crate) const REPO_SELECTOR_MAX_HEIGHT: f32 = 420.0;
