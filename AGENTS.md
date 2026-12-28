# GitSpark UI Agent Guide

GitSpark is a native Rust desktop app built on GPUI (Zed's GPU-accelerated framework) with `gpui-component` v0.5.1 for higher-level UI primitives.

Reference UI: GitHub Desktop (source in `tmp/`).

This repo should not be treated like a web app:
- no DOM
- no CSS cascade
- no browser layout engine
- GPUI uses retained-mode element trees, not immediate mode

## Design system

`design.md` is the visual language — tokens, component specs, elevation, the
type ramp, and the build profiles. `src/ui/theme.rs` is those tokens made
executable and `src/ui/kit/` is the components. Read `design.md` before any UI
change: this file is the agent guide, that one is the spec.

Use the canonical names in `docs/ui-glossary.md` for toolbar blocks, sidebar,
workspace, pickers, splitters and the command block. Follow
`docs/ui-development-process.md` for the reproduction and verification matrix.

## Core Rule

Do not add more ad hoc UI to `src/ui/app.rs` when a reusable primitive or component should exist.

If a pattern appears twice, it is a candidate for extraction.

## Current Architecture

- `src/ui/app.rs` — App state, event loop, action dispatch, top-level composition (~2000 lines)
- `src/ui/sidebar.rs` — Sidebar with TabBar/Tag, virtualized changes/history lists
- `src/ui/toolbar.rs` — Toolbar sections with Icon/Divider components
- `src/ui/workspace.rs` — Diff viewer with intra-line highlighting
- `src/ui/theme.rs` — Centralized color/geometry tokens (GitHub Dark palette)
- `src/ui/status_bar.rs` — Bottom status bar
- `src/ui/ui_state.rs` — NavState, FilterState, SidebarTab, etc.
- `src/ui/domain_state.rs` — CommitState, NetworkState, RepoState, SelectionState

## gpui-component Usage

Components we use from `gpui-component`:
- **TabBar / Tab** — sidebar tab switching
- **Tag** — status tags (A/M/D), HEAD indicator
- **Button + ButtonCustomVariant** — commit button with GitHub blue (#0969da)
- **Divider::vertical()** — toolbar section separators
- **Icon / IconName** — toolbar section icons (FolderOpen, GitHub, ArrowUp, ChevronDown, etc.)
- **ResizablePanelGroup / resizable_panel** — sidebar and file list resizing via `h_resizable()`

## gpui-component Constraints (CRITICAL)

### Input requires Root — DO NOT USE
`gpui_component::Input` calls `Root::read()` internally which panics unless the window root is `gpui_component::Root`. Wrapping in `Root` causes severe performance regression (blink cursor timers, font overrides, constant repaints). We use native GPUI `FocusHandle` + `on_key_down()` for text input instead.

### Button icons need Root — USE UNICODE INSTEAD
`Button::new().icon(IconName::X)` won't render SVG icons without `Root`. Use Unicode characters or plain divs for icon buttons. Only use `Button` for label-only buttons (e.g. commit button).

### Popover requires Selectable trait
`Popover.trigger()` requires the `Selectable` trait. `Stateful<Div>` doesn't implement it. Hand-roll dropdowns/overlays instead.

### Badge is an absolute overlay
`Badge::new().count(N)` renders as an absolutely positioned notification dot — not an inline counter. For inline count pills (like tab bar counters), use a styled `div()` with pill styling.

### Theme must be forced dark
Call `gpui_component::Theme::change(ThemeMode::Dark, None, cx)` in `main.rs` before opening the window. Without this, components follow system appearance which may be light.

## Text Input Pattern (Native GPUI)

Since `gpui_component::Input` is unusable without Root:

```rust
// State on the app struct:
summary_focus: FocusHandle,    // cx.focus_handle() in new()
summary_cursor: usize,         // byte offset into the string

// In render, check focus:
let focused = self.summary_focus.is_focused(window);

// Element:
div()
    .id("field-id")
    .track_focus(&self.summary_focus)  // makes it focusable
    .on_key_down(cx.listener(Self::handle_key))  // captures input
    .child(text_with_cursor)

// Key handling:
fn handle_key(&mut self, event: &KeyDownEvent, _win: &mut Window, cx: &mut Context<Self>) {
    let ks = &event.keystroke;
    if ks.modifiers.secondary() { /* Cmd+V paste, etc. */ }
    match ks.key.as_str() {
        "backspace" => { /* delete before cursor */ }
        "left" | "right" => { /* move cursor */ }
        _ => {
            if let Some(ref ch) = ks.key_char {
                // insert ch at cursor position
            }
        }
    }
}
```

Key details:
- `Keystroke.modifiers.secondary()` = Cmd on macOS (NOT `.command`)
- `Keystroke.key_char` = typed character; `.key` = key name ("backspace", "enter", etc.)
- `cx.read_from_clipboard()` for paste support
- Track cursor as byte offset; use char boundary helpers for safe movement
- Every visible text field must have `.track_focus(...)`, `.key_context("text-field")`, and `.on_key_down(...)`. If a filter/input renders a placeholder but cannot accept real keyboard input on macOS, it is not implemented correctly.

## Mac Visual Verification

Mac UI work must be tested visually in the native app, not only through automation. Verify UI behavior with both:
- Real native-app visual checks for hit targets, modal placement, loading/error messages, contrast, scrolling, and actual keyboard input.
- The app's native automation state for semantic comparison (`test_tree`, `snapshot`, stable IDs, enabled/selected state).

When checking a feature, compare what is visible with the automation state. Example: if the UI shows `1 changed files`, the automation snapshot should report one change; if a button looks disabled, the automation node should be disabled too.

Mac UI work is not done if only automation passes. It must also be checked visually in the native app.

## Flex Layout Gotchas (CRITICAL)

### Vertical centering in scroll containers
`v_flex().flex_1().overflow_y_scroll()` will vertically center children when content is shorter than the container. Fix: separate the scroll container from the content wrapper:

```rust
// BAD — centers children:
v_flex().flex_1().overflow_y_scroll().child(item1).child(item2)

// GOOD — content stays at top:
div().flex_1().overflow_y_scroll().child(
    div().flex().flex_col().w_full()
        .child(item1)
        .child(item2)
)
```

### Use uniform_list for long lists
All repeated lists (changes, history, file lists) must use `uniform_list` for viewport-aware rendering. Never use a plain `for` loop to add hundreds of children.

```rust
uniform_list("list-id", items.len(), move |range, _win, _cx| {
    range.map(|ix| render_row(&items[ix]).into_any_element()).collect()
})
.flex_1()
.with_sizing_behavior(ListSizingBehavior::Infer)
```

### Resizable panels
Use `gpui_component::resizable::{h_resizable, resizable_panel}`:

```rust
h_resizable("panel-group-id")
    .child(resizable_panel().size(px(260.0)).size_range(px(200.0)..px(400.0)).child(sidebar))
    .child(resizable_panel().child(workspace))
```

Panels fill their parent. Don't hardcode widths on child content — use `.size_full()`.

## Theme Color Mapping (GitHub Desktop)

All colors are in `src/ui/theme.rs`, which carries two families: **Zed One**
(default, described by the tables in `design.md` §2–§3) and **GitHub Desktop**
(`design.md` §13.1). Key GitHub Desktop mappings:

| Token | Dark | Light | GitHub Desktop Variable |
|-------|------|-------|------------------------|
| `toolbar_bg()` | #1d2125 | #24292e | `darken($gray-900, 3%)` / `$gray-900` |
| `toolbar_button_border()` | #141414 | #e1e4e8 | `--box-border-color` |
| `toolbar_hover_bg()` | #2f363d | #2f363d | `$gray-800` (both arms) |
| `commit_button_bg()` | #0366d6 | #0366d6 | `$blue` |
| `accent()` | #0366d6 | #0366d6 | `--focus-color` |
| `bg()` | #24292e | #ffffff | `$gray-900` / `$white` |
| `panel_bg()` | #24292e | #ffffff | `--background-color` (dialogs, sidebar) |
| `text_main()` | #f6f8fa | #24292e | `--text-color` |
| `text_muted()` | #959da5 | #6a737d | `--text-secondary-color` |

The GitHub Desktop light **toolbar is dark** ($gray-900); use `toolbar_text()`
and `toolbar_text_muted()` for toolbar/title-bar content instead of
`text_main()`/`text_muted()`. The source is primer-support v4
(`$gray-900` = `#24292e`, `$blue` = `#0366d6`).

On Windows/Linux the window has a custom title strip (`src/ui/titlebar.rs`)
with the GitHub Desktop menu bar (`File`, `Edit`, `View`, `Repository`,
`Branch`, `Help`) and, on Windows, custom window controls. On GPUI 0.2.2 do
not put `prevent_default` on the window-control mouse-down handler — it stops
the native non-client button press. Settings are `File ▸ Options`; the gear in
the commit form is reserved for GitHub Desktop's "Configure commit options".

Font: `system-ui` (San Francisco on macOS), base size 12px.

## Stable ID Rule

Every repeated row, popup, selector, checkbox-like control, text input, and scroll area must have an explicit stable ID.

Preferred ID sources: repo path, file path, commit SHA, branch name, enum key.

Use `SharedString::from(format!("prefix-{}", key))` for dynamic IDs.

## Composition Rules

`src/ui/app.rs` should be:
- app state
- event loop
- action dispatch
- top-level screen composition

It should NOT keep:
- custom dropdown implementations
- custom text field styling
- repeated row rendering logic
- repeated popup lifecycle code

## Do / Don't

Do:
- reuse `src/ui/theme.rs` tokens for all colors, sizes, radii
- use `uniform_list` for any list that could exceed ~20 items
- use `h_resizable` / `resizable_panel` for adjustable panel layouts
- use `cx.listener()` for entity callbacks on gpui-component widgets
- thread `&Window` through render methods when `FocusHandle::is_focused()` is needed
- prefer small Rust functions over giant render closures

Do not:
- use `gpui_component::Input` or `Root` (performance killer)
- use `Button::new().icon(IconName::X)` without Root (icons won't render)
- use `Badge` for inline counters (it's an absolute overlay)
- add `v_flex().flex_1().overflow_y_scroll()` for lists (causes centering)
- hardcode panel widths when using resizable panels
- leave repeated interactive widgets without explicit IDs

## Definition Of Done For UI Work

A UI change is not done unless:
- repeated patterns are extracted when appropriate
- IDs are stable
- hover/active/selected states are explicit
- geometry comes from tokens or helpers
- lists use `uniform_list` for virtualization
- `src/ui/app.rs` is simpler, not more crowded
- the bug was reproduced with the exact layout, sidebar width, zoom, worktree
  count, active tab and selected item that affect it
- the after-check shows the previously wrong element, not only its surrounding
  window, and both normal and boundary states were checked where relevant

## Local build lock

In this project the user has authorized stopping a running `gitspark.exe` when
it blocks rebuilding `target\debug\gitspark.exe`. Close only that GitSpark
instance, rebuild, then relaunch it if it was open. Do not rename the
executable as the routine workaround.


## Releasing

Tagging is not the last step. After every release:

1. **Write the GitHub release notes.** The workflow creates the release with
   `--generate-notes`, which produces nothing but a compare link. Replace it:
   `gh release edit vX.Y.Z --notes-file <file> --title "vX.Y.Z — <headline>"`.
   Write for someone deciding whether to update — what changed and why it
   matters — not a commit log. Say plainly what is still broken or unsigned.
2. **Check the update manifest published.** `updates/<channel>/latest.json`
   must be committed to `master` AND serving from Pages, and its `version` must
   match the tag. Two releases shipped without a usable manifest before this was
   caught, so verify it rather than assuming:
   `curl -s https://jacobsamro.github.io/GitSpark/updates/release/latest.json`
3. **Confirm every platform asset uploaded**, and that the checksums in the
   manifest match `SHA256SUMS.txt`.
4. **Update `CHANGELOG.md`** — it is the source the notes are written from, and
   it should be edited before the tag, not after.

## Guidelines

- Do not change existing comments, remove them only if its irrelavent
