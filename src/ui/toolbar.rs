use std::time::Duration;

use gpui::prelude::FluentBuilder as _;
use gpui::*;
use gpui_component::divider::Divider;
use gpui_component::{Icon, IconName, h_flex, v_flex};

use crate::ui::theme;
use crate::ui::theme::z;

// ---------------------------------------------------------------------------
// Section geometry (base values, scaled by theme::z())
// ---------------------------------------------------------------------------

const SECTION_ICON_SIZE: f32 = 16.0;
const SECTION_INNER_PADDING: f32 = 10.0;
const SECTION_GAP: f32 = 10.0;
const CARET_ICON_SIZE: f32 = 10.0;
const BADGE_PILL_RADIUS: f32 = 8.0;

pub const BRANCH_SECTION_WIDTH: f32 = 300.0;
pub const NETWORK_SECTION_WIDTH: f32 = 231.0;
pub const SECTION_DIVIDER_WIDTH: f32 = 1.0;
pub const NETWORK_DROPDOWN_WIDTH: f32 = 300.0;

/// GitHub Desktop's resizable toolbar/sidebar geometry.
///
/// The sidebar minimum and the right-block defaults are the values in
/// GitHub Desktop's `app-store.ts`; the maximum is derived from the window
/// rather than being a fixed number.
pub const GD_SIDEBAR_MIN_WIDTH: f32 = 220.0;
pub const GD_SIDEBAR_DEFAULT_WIDTH: f32 = 250.0;
pub const GD_TOOLBAR_SECTION_DEFAULT_WIDTH: f32 = 230.0;
pub const GD_TOOLBAR_RESIZE_HANDLE_WIDTH: f32 = 6.0;
/// The Tabs layout keeps its existing right-hand toolbar blocks. Their total
/// width is the space the sidebar must leave available.
pub const TABS_TOOLBAR_RESERVED_WIDTH: f32 =
    BRANCH_SECTION_WIDTH + SECTION_DIVIDER_WIDTH + NETWORK_SECTION_WIDTH;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GdResizeHandle {
    Sidebar,
    Worktree,
    Branch,
    Network,
}

impl GdResizeHandle {
    pub const fn key(self) -> &'static str {
        match self {
            GdResizeHandle::Sidebar => "sidebar",
            GdResizeHandle::Worktree => "worktree",
            GdResizeHandle::Branch => "branch",
            GdResizeHandle::Network => "network",
        }
    }

    pub const fn default_width(self) -> f32 {
        match self {
            GdResizeHandle::Sidebar => GD_SIDEBAR_DEFAULT_WIDTH,
            GdResizeHandle::Worktree
            | GdResizeHandle::Branch
            | GdResizeHandle::Network => GD_TOOLBAR_SECTION_DEFAULT_WIDTH,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GdToolbarWidthRequest {
    pub sidebar: f32,
    pub worktree: f32,
    pub branch: f32,
    pub network: f32,
}

impl Default for GdToolbarWidthRequest {
    fn default() -> Self {
        Self {
            sidebar: GD_SIDEBAR_DEFAULT_WIDTH,
            worktree: GD_TOOLBAR_SECTION_DEFAULT_WIDTH,
            branch: GD_TOOLBAR_SECTION_DEFAULT_WIDTH,
            network: GD_TOOLBAR_SECTION_DEFAULT_WIDTH,
        }
    }
}

impl GdToolbarWidthRequest {
    pub fn with_width(self, handle: GdResizeHandle, width: f32) -> Self {
        match handle {
            GdResizeHandle::Sidebar => Self { sidebar: width, ..self },
            GdResizeHandle::Worktree => Self { worktree: width, ..self },
            GdResizeHandle::Branch => Self { branch: width, ..self },
            GdResizeHandle::Network => Self { network: width, ..self },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GdToolbarWidths {
    pub sidebar: f32,
    pub worktree: f32,
    pub branch: f32,
    pub network: f32,
}

impl GdToolbarWidths {
    pub fn width(self, handle: GdResizeHandle) -> f32 {
        match handle {
            GdResizeHandle::Sidebar => self.sidebar,
            GdResizeHandle::Worktree => self.worktree,
            GdResizeHandle::Branch => self.branch,
            GdResizeHandle::Network => self.network,
        }
    }

    pub fn scaled(self, factor: f32) -> Self {
        Self {
            sidebar: self.sidebar * factor,
            worktree: self.worktree * factor,
            branch: self.branch * factor,
            network: self.network * factor,
        }
    }
}

/// Match GitHub Desktop's CSS-like constraint: a minimum wins when the
/// computed maximum falls below it.
fn gd_constrain(value: f32, min: f32, max: f32) -> f32 {
    value.clamp(min, max.max(min))
}

pub fn sidebar_width_for_window(
    window_width: f32,
    reserved_width: f32,
    requested_width: f32,
) -> f32 {
    let max_sidebar_width =
        (window_width - reserved_width).max(GD_SIDEBAR_MIN_WIDTH);
    gd_constrain(
        requested_width,
        GD_SIDEBAR_MIN_WIDTH,
        max_sidebar_width,
    )
}

pub fn tabs_sidebar_width(window_width: f32, requested_width: f32) -> f32 {
    sidebar_width_for_window(
        window_width,
        TABS_TOOLBAR_RESERVED_WIDTH,
        requested_width,
    )
}

fn gd_right_toolbar_widths(
    available: f32,
    show_worktree: bool,
    request: GdToolbarWidthRequest,
) -> (f32, f32, f32) {
    let num_buttons = if show_worktree { 3.0 } else { 2.0 };
    let available = available.max(0.0);
    let per_button = available / num_buttons;

    let worktree_min = (per_button - 10.0).min(170.0);
    let worktree_max = available - GD_TOOLBAR_SECTION_DEFAULT_WIDTH * 2.0;
    let worktree = gd_constrain(request.worktree, worktree_min, worktree_max);

    let branch_min = if GD_TOOLBAR_SECTION_DEFAULT_WIDTH > per_button {
        per_button - 10.0
    } else {
        GD_TOOLBAR_SECTION_DEFAULT_WIDTH
    };
    let branch_max = available
        - (if show_worktree { worktree } else { 0.0 })
        - GD_TOOLBAR_SECTION_DEFAULT_WIDTH;
    let branch = gd_constrain(request.branch, branch_min, branch_max);

    let network_min = if GD_TOOLBAR_SECTION_DEFAULT_WIDTH > per_button {
        per_button
    } else {
        GD_TOOLBAR_SECTION_DEFAULT_WIDTH
    };
    let network_max = available
        - branch
        - (if show_worktree { worktree } else { 0.0 });
    let network = gd_constrain(request.network, network_min, network_max);

    (worktree, branch, network)
}

/// Resolve the stored widths against the current window, left to right.
///
/// The right blocks are measured once against the width left at the sidebar
/// minimum and then held fixed for this window. Their combined width is what
/// the sidebar must leave available. Deliberately not recomputing the blocks
/// after the sidebar moves is what keeps their boundaries from shifting as the
/// sidebar reaches its maximum. Worktree still has priority over branch, which
/// has priority over network when space is limited.
pub fn gd_toolbar_widths(
    window_width: f32,
    show_worktree: bool,
    request: GdToolbarWidthRequest,
) -> GdToolbarWidths {
    let available_at_sidebar_min = window_width - GD_SIDEBAR_MIN_WIDTH;
    let (worktree, branch, network) =
        gd_right_toolbar_widths(available_at_sidebar_min, show_worktree, request);
    let reserved_right_width = if show_worktree {
        worktree + branch + network
    } else {
        branch + network
    };
    let max_sidebar_width =
        (window_width - reserved_right_width).max(GD_SIDEBAR_MIN_WIDTH);
    let sidebar = gd_constrain(
        request.sidebar,
        GD_SIDEBAR_MIN_WIDTH,
        max_sidebar_width,
    );

    GdToolbarWidths {
        sidebar,
        worktree,
        branch,
        network,
    }
}

// ---------------------------------------------------------------------------
// Icon source — either a built-in IconName or a custom SVG path
// ---------------------------------------------------------------------------

pub enum ToolbarIcon {
    Name(IconName),
    Svg(&'static str),
}

// ---------------------------------------------------------------------------
// Toolbar section builder (repo & branch)
// ---------------------------------------------------------------------------

pub fn render_toolbar_section(
    id: &str,
    icon: ToolbarIcon,
    description: &str,
    title: &str,
    is_open: bool,
    is_in_progress: bool,
    disabled: bool,
) -> Stateful<Div> {
    // GitHub Desktop's light toolbar is dark, so a closed section needs light
    // text while an open one sits on the reading surface and needs the normal
    // ramp. In Zed the two ramps coincide, so this changes nothing there.
    let (title_color, muted_color) = if is_open {
        (theme::text_main(), theme::text_muted())
    } else {
        (theme::toolbar_text(), theme::toolbar_text_muted())
    };

    let title_row = h_flex().items_center().child(title_label(title, title_color));

    let bg = if is_open {
        theme::bg()
    } else {
        gpui::transparent_black()
    };

    let caret = if is_in_progress {
        div().flex_shrink_0().child(
            Icon::new(IconName::LoaderCircle)
                .size(z(CARET_ICON_SIZE))
                .text_color(muted_color),
        )
    } else if is_open {
        div().flex_shrink_0().child(
            Icon::new(IconName::ChevronUp)
                .size(z(CARET_ICON_SIZE))
                .text_color(muted_color),
        )
    } else {
        caret_icon(muted_color)
    };

    h_flex()
        .id(SharedString::from(id.to_string()))
        .flex_1()
        .h_full()
        .items_center()
        .pl(z(SECTION_INNER_PADDING))
        .pr(z(SECTION_INNER_PADDING))
        .gap(z(SECTION_GAP))
        .bg(bg)
        .child(render_toolbar_icon(icon, title_color))
        .child(
            v_flex()
                .flex_1()
                .gap(z(2.0))
                .overflow_hidden()
                .child(description_label(description, muted_color))
                .child(title_row),
        )
        .child(caret)
        .when(disabled, |style| style.opacity(0.55))
        .when(!disabled, |style| {
            style.cursor_pointer().hover(move |style| {
                // An open section sits on `bg()`; in GitHub Desktop's light
                // arm that is white while the closed toolbar is dark, so the
                // hover fill has to come from the same arm as the background.
                let hover = if is_open {
                    theme::hover_bg()
                } else {
                    theme::toolbar_hover_bg()
                };
                style.bg(hover)
            })
        })
}

// ---------------------------------------------------------------------------
// Network section (split button)
// ---------------------------------------------------------------------------

pub fn render_network_parts(
    action_label: &str,
    description: &str,
    is_publish: bool,
    ahead: usize,
    behind: usize,
    is_in_flight: bool,
    show_dropdown: bool,
    disabled: bool,
) -> (Stateful<Div>, Stateful<Div>) {
    let badges: Option<Div> = if ahead > 0 || behind > 0 {
        let mut row = h_flex().gap(z(4.0));
        if ahead > 0 {
            row = row.child(count_badge(
                &format!("{ahead} \u{2191}"),
                theme::toolbar_text(),
            ));
        }
        if behind > 0 {
            row = row.child(count_badge(
                &format!("{behind} \u{2193}"),
                theme::toolbar_text(),
            ));
        }
        Some(row)
    } else {
        None
    };

    // Icon: rotate-cw for fetch, upload for publish, ArrowUp for push,
    // ArrowDown for pull.
    let lower_label = action_label.to_ascii_lowercase();
    let is_fetch =
        !is_publish && !lower_label.starts_with("push") && !lower_label.starts_with("pull");
    let is_push = lower_label.starts_with("push");

    // Icon: rotate-cw spins for fetch; push/pull nudge toward the direction
    // commits are actually travelling and get a progress rail underneath —
    // the arrow swap on its own gave no sense that anything was happening.
    let icon_element = {
        if is_fetch {
            // Custom rotate-cw SVG, with spin animation when fetching
            let svg_el = gpui::svg()
                .path("icons/rotate-cw.svg")
                .size(z(SECTION_ICON_SIZE))
                .text_color(theme::toolbar_text());
            if is_in_flight {
                div()
                    .flex_shrink_0()
                    .child(svg_el.with_animation(
                        "spin",
                        Animation::new(Duration::from_secs(1)).repeat(),
                        |svg, delta| {
                            svg.with_transformation(Transformation::rotate(percentage(delta)))
                        },
                    ))
                    .into_any_element()
            } else {
                div().flex_shrink_0().child(svg_el).into_any_element()
            }
        } else {
            let svg_path = if is_publish {
                "icons/upload.svg"
            } else if is_push {
                "icons/arrow-up.svg"
            } else {
                "icons/arrow-down.svg"
            };
            let svg_el = gpui::svg()
                .path(svg_path)
                .size(z(SECTION_ICON_SIZE))
                .text_color(theme::toolbar_text());
            if is_in_flight {
                // Positive nudges the arrow down (pull, toward the repo);
                // negative nudges it up (push, out of the repo). `bounce`
                // already shapes delta into a 0 -> 1 -> 0 sweep, so this is
                // one smooth there-and-back per cycle, not a sawtooth.
                let nudge: f32 = if is_push || is_publish { -3.0 } else { 3.0 };
                div()
                    .flex_shrink_0()
                    .child(
                        svg_el.with_animation(
                            "network-nudge",
                            Animation::new(Duration::from_millis(700))
                                .repeat()
                                .with_easing(bounce(ease_in_out)),
                            move |svg, delta| {
                                svg.with_transformation(Transformation::translate(point(
                                    px(0.0),
                                    px(nudge * delta),
                                )))
                            },
                        ),
                    )
                    .into_any_element()
            } else {
                div().flex_shrink_0().child(svg_el).into_any_element()
            }
        }
    };

    let title_row = h_flex()
        .items_center()
        .gap(z(6.0))
        .child(title_label(action_label, theme::toolbar_text()));

    let mut main_area = h_flex()
        .id("network-main")
        .flex_1()
        .h_full()
        .items_center()
        .pl(z(SECTION_INNER_PADDING))
        .gap(z(SECTION_GAP))
        .child(icon_element)
        .child(
            v_flex()
                .flex_1()
                .gap(z(2.0))
                .overflow_hidden()
                .child(title_row)
                .child(description_label(&description, theme::toolbar_text_muted())),
        )
        .when(disabled, |style| style.opacity(0.55))
        .when(!disabled, |style| {
            style
                .cursor_pointer()
                .hover(|style| style.bg(theme::toolbar_hover_bg()))
        });

    // Badges at the top level of main_area for vertical centering
    if let Some(b) = badges {
        main_area = main_area.child(b).pr(z(SECTION_INNER_PADDING));
    }

    // Progress rail: an indeterminate sweep along the bottom edge while a
    // push or pull is running. Git gives no byte-level progress to report,
    // so this reads as "something is moving", not "X% done".
    if is_in_flight && !is_fetch {
        main_area = main_area.relative().child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(px(2.0))
                .overflow_hidden()
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .w(relative(0.4))
                        .rounded(px(1.0))
                        .bg(theme::accent())
                        .with_animation(
                            "network-rail-sweep",
                            Animation::new(Duration::from_millis(1000)).repeat(),
                            |bar, delta| bar.left(relative(-0.4 + delta * 1.4)),
                        ),
                ),
        );
    }

    let caret_bg = if show_dropdown {
        theme::bg()
    } else {
        gpui::transparent_black()
    };

    let caret_color = if show_dropdown {
        theme::text_muted()
    } else {
        theme::toolbar_text_muted()
    };

    let caret_zone = div()
        .id("network-caret")
        .flex()
        .h_full()
        .flex_shrink_0()
        .px(z(8.0))
        .items_center()
        .justify_center()
        .bg(caret_bg)
        .border_l_1()
        .border_color(theme::toolbar_border())
        .child(
            Icon::new(if show_dropdown {
                IconName::ChevronUp
            } else {
                IconName::ChevronDown
            })
            .size(z(CARET_ICON_SIZE))
            .text_color(caret_color),
        )
        .when(disabled, |style| style.opacity(0.55))
        .when(!disabled, |style| {
            style.cursor_pointer().hover(move |style| {
                let hover = if show_dropdown {
                    theme::hover_bg()
                } else {
                    theme::toolbar_hover_bg()
                };
                style.bg(hover)
            })
        });

    (main_area, caret_zone)
}

// ---------------------------------------------------------------------------
// Reusable micro-elements
// ---------------------------------------------------------------------------

fn render_toolbar_icon(icon: ToolbarIcon, color: Hsla) -> Div {
    match icon {
        ToolbarIcon::Name(name) => div().flex_shrink_0().child(
            Icon::new(name)
                .size(z(SECTION_ICON_SIZE))
                .text_color(color),
        ),
        ToolbarIcon::Svg(path) => div().flex_shrink_0().child(
            gpui::svg()
                .path(path)
                .size(z(SECTION_ICON_SIZE))
                .text_color(color),
        ),
    }
}

fn caret_icon(color: Hsla) -> Div {
    div().flex_shrink_0().child(
        Icon::new(IconName::ChevronDown)
            .size(z(CARET_ICON_SIZE))
            .text_color(color),
    )
}

fn description_label(text: &str, color: Hsla) -> Div {
    div()
        .text_size(z(theme::FONT_SIZE_SM))
        .text_color(color)
        .overflow_x_hidden()
        .whitespace_nowrap()
        .child(text.to_string())
}

fn title_label(text: &str, color: Hsla) -> Div {
    div()
        .text_size(z(theme::FONT_SIZE))
        .text_color(color)
        .font_weight(FontWeight::SEMIBOLD)
        .overflow_x_hidden()
        .whitespace_nowrap()
        .child(text.to_string())
}

fn count_badge(text: &str, color: Hsla) -> Div {
    div()
        .px(z(6.0))
        .py(z(2.0))
        .rounded(z(BADGE_PILL_RADIUS))
        .bg(theme::toolbar_badge_bg())
        .text_size(z(theme::FONT_SIZE_XS))
        .text_color(color)
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.to_string())
}

// ---------------------------------------------------------------------------
// Vertical divider
// ---------------------------------------------------------------------------

pub fn vertical_divider() -> Divider {
    Divider::vertical().color(theme::toolbar_border())
}

#[cfg(test)]
mod tests {
    use super::{
        GD_SIDEBAR_MIN_WIDTH, GdToolbarWidthRequest, TABS_TOOLBAR_RESERVED_WIDTH,
        gd_toolbar_widths, tabs_sidebar_width,
    };

    #[test]
    fn github_desktop_defaults_are_250_and_230() {
        let widths = gd_toolbar_widths(1400.0, true, GdToolbarWidthRequest::default());

        assert_eq!(widths.sidebar, 250.0);
        assert_eq!(widths.worktree, 230.0);
        assert_eq!(widths.branch, 230.0);
        assert_eq!(widths.network, 230.0);

        let without_worktree =
            gd_toolbar_widths(1400.0, false, GdToolbarWidthRequest::default());
        assert_eq!(without_worktree.sidebar, 250.0);
        assert_eq!(without_worktree.branch, 230.0);
        assert_eq!(without_worktree.network, 230.0);
    }

    #[test]
    fn sidebar_maximum_is_window_minus_the_default_right_blocks() {
        let request = GdToolbarWidthRequest {
            sidebar: 10_000.0,
            ..GdToolbarWidthRequest::default()
        };

        assert_eq!(
            gd_toolbar_widths(1200.0, true, request).sidebar,
            1200.0 - 3.0 * 230.0
        );
        assert_eq!(
            gd_toolbar_widths(1200.0, false, request).sidebar,
            1200.0 - 2.0 * 230.0
        );
    }

    #[test]
    fn sidebar_minimum_is_220_even_on_narrow_windows() {
        let request = GdToolbarWidthRequest {
            sidebar: 400.0,
            ..GdToolbarWidthRequest::default()
        };

        let widths = gd_toolbar_widths(900.0, true, request);
        assert_eq!(widths.sidebar, GD_SIDEBAR_MIN_WIDTH);
        assert_eq!(widths.worktree, 220.0);
        assert_eq!(widths.branch, 230.0);
        assert_eq!(widths.network, 230.0);
    }

    #[test]
    fn right_blocks_shrink_in_worktree_branch_network_order() {
        let request = GdToolbarWidthRequest {
            sidebar: 400.0,
            ..GdToolbarWidthRequest::default()
        };

        let widths = gd_toolbar_widths(880.0, true, request);
        assert_eq!(widths.sidebar, GD_SIDEBAR_MIN_WIDTH);
        assert_eq!(widths.worktree, 200.0);
        assert_eq!(widths.branch, 230.0);
        assert_eq!(widths.network, 230.0);
        assert!((widths.sidebar + widths.worktree + widths.branch + widths.network - 880.0).abs() < 0.01);
    }

    #[test]
    fn resized_widths_are_constrained_against_the_window() {
        let request = GdToolbarWidthRequest {
            sidebar: 250.0,
            worktree: 260.0,
            branch: 300.0,
            network: 270.0,
        };
        let wide = gd_toolbar_widths(1200.0, true, request);
        assert_eq!(wide.worktree, 260.0);
        assert_eq!(wide.branch, 300.0);
        assert_eq!(wide.network, 270.0);

        let narrow = gd_toolbar_widths(960.0, true, request);
        assert_eq!(narrow.sidebar, 220.0);
        assert_eq!(narrow.worktree, 260.0);
        assert_eq!(narrow.branch, 250.0);
        assert_eq!(narrow.network, 230.0);
    }

    #[test]
    fn sidebar_limit_preserves_widened_right_blocks() {
        let request = GdToolbarWidthRequest {
            sidebar: 10_000.0,
            worktree: 230.0,
            branch: 320.0,
            network: 250.0,
        };
        let widths = gd_toolbar_widths(1200.0, true, request);

        assert_eq!(widths.sidebar, 400.0);
        assert_eq!(widths.worktree, 230.0);
        assert_eq!(widths.branch, 320.0);
        assert_eq!(widths.network, 250.0);
        assert!(
            (widths.sidebar + widths.worktree + widths.branch + widths.network - 1200.0)
                .abs()
                < 0.01
        );
    }

    #[test]
    fn right_block_boundaries_do_not_shift_at_sidebar_maximum() {
        let request = GdToolbarWidthRequest {
            sidebar: 10_000.0,
            worktree: 180.0,
            branch: 180.0,
            network: 180.0,
        };
        let widths = gd_toolbar_widths(950.0, true, request);

        assert_eq!(widths.sidebar, 310.0);
        assert_eq!(widths.worktree, 180.0);
        assert_eq!(widths.branch, 230.0);
        assert_eq!(widths.network, 230.0);
        assert!(
            (widths.sidebar + widths.worktree + widths.branch + widths.network - 950.0)
                .abs()
                < 0.01
        );
    }

    #[test]
    fn tabs_sidebar_uses_the_same_minimum_default_and_window_limit() {
        assert_eq!(tabs_sidebar_width(1400.0, 250.0), 250.0);
        assert_eq!(
            tabs_sidebar_width(1400.0, 10_000.0),
            1400.0 - TABS_TOOLBAR_RESERVED_WIDTH
        );
        assert_eq!(
            tabs_sidebar_width(600.0, 400.0),
            GD_SIDEBAR_MIN_WIDTH
        );
        assert_eq!(TABS_TOOLBAR_RESERVED_WIDTH, 532.0);
    }
}
