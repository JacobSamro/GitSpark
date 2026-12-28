# GitSpark Plans

Working list of follow-ups agreed with the user. Not a release changelog —
items move here until they are implemented, then they land in `CHANGELOG.md`.

## Goals

The through-line for every item on this list is:

- **Faster** — more responsive UI, no work that blocks the frame thread.
- **Leaner** — lower memory consumption.
- **Better UX** — closer to the GitHub Desktop workflow and visual language.

When several solutions are possible, prefer the one that advances these three
goals. GitHub Desktop is the reference for behaviour and visual language, not
something to copy blindly: port the intent, not the implementation.

## Workflow

- `master` is the stable line of the fork. **Do not push directly to it.**
- Do work in feature branches (`feat/...`, `fix/...`) and push them to `origin`
  (the `yunatel/GitSpark` fork).
- Changes reach `master` through a pull request from a feature branch.
- Before opening or merging a PR, refresh the branch with upstream:
  ```powershell
  git fetch upstream
  git merge upstream/master
  ```
- To update fork `master` itself from upstream without extra features:
  ```powershell
  git fetch upstream
  git switch master
  git merge --ff-only upstream/master
  git push origin master
  ```
- The GitHub Desktop theme is being developed on
  `feat/github-desktop-theme`.

## 1. Crash when adding a repository

**Status:** Fixed

The app quit after clicking **+** (top-right) and opening the folder picker.
Cause: `rfd`'s synchronous `pick_folder()` ran on the UI thread and spun the
OS dialog's message loop there. When a repository load or the update-check
timer completed while the dialog was open, Windows dispatched GPUI's queued
work back into the app, a re-entrant `AppCell::borrow_mut` panicked, and the
panic crossing the window procedure aborted the process (`0xC0000409`).

The folder picker now uses `rfd::AsyncFileDialog`, which runs the dialog on its
own thread and resolves back onto the UI thread once the user chooses a folder.
This applies to add repository, the Create/Clone "Choose…" buttons and Add
worktree.

## 2. Add themes that match GitHub Desktop

**Status:** Implemented and under visual refinement (`feat/github-desktop-theme`)

GitHub Desktop itself ships **Light**, **Dark**, and **System** (following the
OS); its palettes come from `app/styles/_variables.scss` (light) and
`app/styles/themes/_dark.scss` (dark). GitSpark now keeps its Zed One family
and adds **GitHub Desktop** as a second theme family: Settings ▸ Appearance has
a Theme family picker (Zed One / GitHub Desktop) alongside the existing
Light / Dark / System switch. The family is persisted in
`AppSettings.theme_family` and is orthogonal to `appearance`.

Implemented:
- `src/ui/theme.rs` gained `ThemeFamily`; every family-dependent token picks
  per family and arm, and the GitHub Desktop values are transcribed from the
  source SCSS (Primer v4 resolved).
- The GitHub Desktop light toolbar stays dark, with dedicated
  `toolbar_text()` / `toolbar_text_muted()` tokens; the toolbar, title bar,
  repo tabs, update indicator and repo-selector header follow those.
- Settings ▸ Appearance has the new family picker, the appearance cards preview
  the active family, and automation exposes `settings-theme-family-zed` /
  `settings-theme-family-github-desktop`.
- `design.md` §13.1 and `AGENTS.md` document the mapping; `CHANGELOG.md`
  records the change.

Visual pass against the installed GitHub Desktop 4.0.1 (dark and light) found
and fixed a second surface-mapping mistake: GitHub Desktop's sidebar, dialogs,
changes headers, commit form and inputs are not all `--box-background-color`.
The sidebar/dialog surface is `--background-color`, the changes header and
commit form are `--box-alt-background-color`, and inputs are
`--box-background-color`; the tokens now distinguish those. Windows now draws
its own title strip instead of the native one (see item 3), so the pale system
frame that did not follow the app is gone.

Still to do: compare both families and all three appearance values side by side
with GitHub Desktop after the next build, especially the toolbar/title-bar
composition in the light theme.

## 3. GitHub Desktop-style menu bar in the window chrome

**Status:** Implemented on `feat/github-desktop-theme` — visual refinement ongoing

Windows and Linux now draw the GitHub Desktop menu strip (`File`, `Edit`,
`View`, `Repository`, `Branch`, `Help`) as the top row of the client area.
On Windows the native title bar is gone and custom minimize / maximize-restore
/ close buttons live at the right end of that strip; repository tabs moved to
their own row below. Settings moved to `File ▸ Options` (macOS keeps its app
menu), and Windows/Linux primary shortcuts now use `Ctrl` instead of `Win`.

Remaining polish:
- decide how much of GitHub Desktop's menu layout to mirror item by item
  (e.g. `Find` in Edit, `Worktrees` in View);
- keyboard navigation of the top-level menu bar (Alt/arrows, Home/End,
  Enter/Space, Escape; focus returns to the invoking control), as part of
  the app-wide keyboard work in 13.3;
- check Windows snap/taskbar behaviour of the frameless window;
- decide whether Linux should also use client-side window controls (currently
  it keeps the window manager's frame and only adds the menu row).

## 4. Configure commit options (the gear in the commit form)

**Status:** Open

GitHub Desktop's gear button in the commit form opens a commit-options
popover; GitSpark's gear used to open Global Settings instead, which is the
wrong action. Settings now live in `File ▸ Options`; the gear is temporarily
omitted. Next: port GitHub Desktop's "Configure commit options" popover and
put the gear back there.

The popover must also be fully keyboard-operable: the gear is reachable by
Tab, Enter/Space/ArrowDown opens the popover, focus moves into it, its options
are navigable with the arrow keys, Escape closes it and focus returns to the
gear. See 13.3.

## 5. Progress bar on the Fetch origin button

**Status:** Open

While a fetch (and the other network actions) is running, GitHub Desktop shows
a progress bar across the background of the Fetch origin button. GitSpark
already has an indeterminate sweep for push/pull, but it is not drawn for
Fetch, and the visual does not match GitHub Desktop's button background bar.
Make the progress treatment consistent for Fetch, Pull, Push, Publish branch
and Publish repository, using GitHub Desktop's appearance as the reference.

## 6. Smoothly stop the Fetch rotation animation

**Status:** Open

The Fetch icon currently spins with a repeating animation and snaps back to
its original orientation when the request finishes. GitHub Desktop lets the
rotation decelerate into the starting position. Animate the final rotation
back to 0° (or otherwise ease it out) instead of abruptly removing the
animation, and make sure the same treatment applies when switching between
Fetch/Pull/Push states.

## 7. Dim menu-bar text when the window is inactive

**Status:** Open

In GitHub Desktop, the `File`, `Edit`, `View`, `Repository`, `Branch` and
`Help` labels dim when the window loses focus. GitSpark's custom menu strip
currently keeps the active-window colours. Track window activation and apply
the inactive/muted menu-bar text colour (including hover/open states) to match
GitHub Desktop.

## 8. Publish branch split button and dropdown geometry

**Status:** Open

The Publish branch control should match GitHub Desktop's split-button shape:
the main part labelled `Publish branch` and a narrow chevron button on its
right for opening the dropdown. The `Fetch origin` dropdown should align with
the button and match its width (the button's side), rather than using the
current fixed network-dropdown width. Reuse the existing network dropdown
behaviour and verify the split button in both the unpublished and published
states.

Both halves must be reachable and operable from the keyboard. Opening the
dropdown moves focus into it, arrow keys/Enter choose an item, Escape closes
it and returns focus to the button. The overlay and focus behaviour is part
of 13.3.

## 9. Current Worktree dropdown covers the panel splitter

**Status:** Fixed on `feat/gd-toolbar-layout`.

When the Current Worktree dropdown is open, a horizontal/vertical line —
probably the resizable-panel grid splitter — can render across the dropdown
instead of behind it. Check the overlay z-order and hit-testing against the
splitter, and make the dropdown render above the splitter (or temporarily
disable the splitter while the picker is open) without breaking window
resizing or dropdown dismissal.

Keyboard access is part of the same fix: opening the dropdown moves focus into
it, Escape closes it and returns focus to the Current Worktree control, and
the splitter must not intercept keys or paint over focused content. See 13.3.

Implementation: the Current Worktree overlay is now mounted on the window
root, above the resizable panels and splitter, in both toolbar layouts.
Opening it still focuses the filter; Escape closes it and returns focus to the
Current Worktree toolbar section.

## 10. Switch Branch dialog should match GitHub Desktop styling and button order

**Status:** Open

In GitHub Desktop the two choices in the Switch Branch dialog ("Leave my
changes…" / "Bring my changes…") sit flush in one shared bordered group, with
a single divider between them. In GitSpark each option is its own rounded card
with a 6px gap, which looks looser than the reference.

Make the options a single "слипшийся" group: one outer border, no per-row
gap, rows touching and separated only by a divider, with the selected row still
marked by its accent border/highlight. Check both the dark and light themes in
the native app against GitHub Desktop.

Also swap the dialog's footer buttons on Windows/Linux to match GitHub Desktop:
the primary `Switch Branch` button goes on the left and `Cancel` on the right
(currently GitSpark renders `Cancel` first, then the primary action). On macOS
GitHub Desktop keeps `Cancel` first, then the primary button.

Relevant code: `render_stash_and_switch_dialog` in
`src/ui/app/change_dialogs.rs` (the `.gap(theme::z(6.0))`, the two
`render_branch_switch_option` children, and the footer `h_flex` that renders
`stash-cancel` before `stash-switch`) and `render_branch_switch_option` in
`src/ui/app/helpers.rs` (per-row `rounded`, `border_1`, background and hover).

GitHub Desktop reference (`development`):

- The two options are one `VerticalSegmentedControl` — a `fieldset` with a
  single radio group — not two independent cards. "Joined" is CSS: each item
  has one border with `border-bottom: 0`, and only `:last-child` gets its
  bottom border; top radii only on `:first-child`, bottom radii only on
  `:last-child`. See
  [vertical-segmented-control.scss](https://github.com/desktop/desktop/blob/development/app/styles/ui/_vertical-segmented-control.scss#L19-L34)
  and the markup in
  [stash-and-switch-branch-dialog.tsx](https://github.com/desktop/desktop/blob/development/app/src/ui/stash-changes/stash-and-switch-branch-dialog.tsx#L98-L124).
- Each item is title (semibold, ellipsis) + description (secondary colour);
  the radio is top-aligned with the title. Hover/focus only changes the
  background; there is no separate selected-row accent border in GD.
- Width is 450px in
  [_stash-changes.scss](https://github.com/desktop/desktop/blob/development/app/styles/ui/dialogs/_stash-changes.scss#L3-L5).
  GD's dialog has no "Files affected" list at all — that list is a GitSpark
  addition, so decide explicitly whether to keep it.
- When **Leave** is selected and the branch already has an associated stash,
  GD first asks whether to overwrite it
  ([L82-L96](https://github.com/desktop/desktop/blob/development/app/src/ui/stash-changes/stash-and-switch-branch-dialog.tsx#L82-L96)).
- Footer order is platform-specific: primary (OK) first on Windows/Linux,
  Cancel first on macOS
  ([ok-cancel-button-group.tsx](https://github.com/desktop/desktop/blob/development/app/src/ui/dialog/ok-cancel-button-group.tsx#L175-L192)).
  So swap the order on Windows/Linux but keep Cancel first on macOS.
- While stashing, GD shows a loading state and disables the dialog, closing it
  in `finally`
  ([L57-L79](https://github.com/desktop/desktop/blob/development/app/src/ui/stash-changes/stash-and-switch-branch-dialog.tsx#L57-L79)).
  Double-clicking an option submits the dialog.
- Title is "Switch branch" on non-macOS and "Switch Branch" on macOS.

Keyboard and focus behaviour is part of the same pass: give the radio group a
single tab stop with arrow-key movement, keep Tab focus inside the modal,
Escape cancels, focus returns to the control that opened the dialog, and
keyboard activation of both options and footer buttons matches the mouse
path. See 13.3.

## 11. "Bring my changes" branch switch can look like the button does nothing

**Status:** Fixed on `fix/branch-switch-bring-changes`.

Repro: in a repo with modified tracked files, open the Switch Branch dialog,
pick **Bring my changes to master**, and click **Switch Branch**. The dialog
closes and immediately comes back, the branch does not change, and the only
feedback is the status-bar line `Branch switch needs a clean working tree.`

Cause: `switch_branch_with_changes` runs a plain `git switch master`. When a
local file also differs between branches (for example `PLANS.md` after editing
it against a different `master` copy), git refuses with *Your local changes …
would be overwritten by checkout*. That error matches
`branch_switch_needs_stash`, so the `AppEvent::BranchSwitched` error handler
sets `ActiveDialog::StashAndSwitch` again — the same dialog the user just
confirmed reopens, which reads as a dead button.

Fix the bring-changes flow to follow GitHub Desktop: try a plain checkout
first; if local changes would be overwritten, stash → switch → re-apply (pop)
the stash. If the second switch fails after the stash was created, leave the
stash in place rather than restoring it automatically. Surface failures in the
dialog (or at least a visible error) rather than silently reopening it; the
same applies when `git stash push -u` fails in the **Leave my changes** path,
where the dialog closes and the error only reaches the status bar.

On failure, keep focus inside the dialog, show the error there, and move focus
to it or announce it so keyboard and screen-reader users notice it instead of
the dialog silently closing or reopening.

Implementation: `GitClient::switch_branch_with_changes` now returns a
`BranchSwitchOutcome`. Bring first tries a plain switch; only when that fails
because local changes would be overwritten does it create a temporary stash
(without replacing an existing GitSpark stash), switch and pop that stash by
SHA. As in GitHub Desktop, the temporary stash is associated with the target
branch, so a conflicting pop (for example a file that exists only on the
source branch) leaves the conflict and the stash visible on the new branch for
manual resolution. If the second switch fails after the stash was created, the
stash is not restored automatically; it stays in the repository, as in GitHub
Desktop. If restoring after a successful switch conflicts or otherwise fails,
the branch stays switched, the dialog closes and the warning says the changes
remain in the stash; Leave failures after the stash was created behave the
same way. Failures before any mutation keep the dialog open with the error
inside it, and the error receives focus.

Relevant code: `switch_branch_with_changes` and `stash_and_switch_branch` in
`src/ui/app/operations.rs`, `AppEvent::BranchSwitchWithChanges` in
`src/ui/app.rs`, the outcome handling in `process_events`,
`GitClient::switch_branch_with_changes` and `branch_switch_needs_stash` in
`src/git.rs`, and `render_stash_and_switch_dialog`
(`src/ui/app/change_dialogs.rs`).

GitHub Desktop reference (`development`):

- The flow is driven by an explicit `UncommittedChangesStrategy`:
  `AskForConfirmation` (show this dialog), `StashOnCurrentBranch` (Leave),
  `MoveToNewBranch` (Bring). A dialog that already has the user's choice
  passes the strategy explicitly and skips the prompt. See
  [uncommitted-changes-strategy.ts](https://github.com/desktop/desktop/blob/development/app/src/models/uncommitted-changes-strategy.ts)
  and
  [app-store.ts](https://github.com/desktop/desktop/blob/development/app/src/lib/stores/app-store.ts#L5219-L5401).
- **Leave** (`checkoutAndLeaveChanges`): create a stash for the current branch,
  drop the previous associated stash, then check out.
- **Bring** (`checkoutAndBringChanges`): first try a plain checkout. Only if
  it fails with the specific "local changes would be overwritten" error, create
  a stash entry, check out, then `popStashEntry`. If creating the stash fails,
  surface the original checkout error. This is the behaviour item 11 needs.
- If the target branch is already checked out in another worktree, GD switches
  to that worktree instead of trying to check it out here, and asks to remove
  a prunable worktree
  ([app-store.ts](https://github.com/desktop/desktop/blob/development/app/src/lib/stores/app-store.ts#L5248-L5267)).
  Relevant because GitSpark already has worktrees and multiple tabs.
- On detached HEAD / unborn / protected branch GD forces `MoveToNewBranch`
  instead of asking.
- Checkout failures are surfaced as a `CheckoutError` with a retry action; the
  repository is refreshed on both success and failure, and checkout reports
  progress via `git checkout --progress`
  ([checkout.ts](https://github.com/desktop/desktop/blob/development/app/src/lib/git/checkout.ts#L105-L149)).
- Stash creation passes the untracked-file list explicitly rather than using a
  blanket flag
  ([compute](https://github.com/desktop/desktop/blob/development/app/src/lib/stores/app-store.ts#L11095-L11101),
  [git/stash.ts](https://github.com/desktop/desktop/blob/development/app/src/lib/git/stash.ts)).

## 12. Measure GitSpark against GitHub Desktop

**Status:** In progress

Set up repeatable measurements for the three goals (faster, leaner, better UX)
and compare them with the installed GitHub Desktop on the same machine.

Added under `perf/`:
- `measure-gitspark.mjs` — launches a fresh, isolated release instance with the
  automation channel and records: spawn → automation ready, first render, first
  ping, open repository, working-set/private memory idle/after open/after
  actions, snapshot cost, `select_tab` / `select_change` command RTT,
  `refresh_repo` completion, and (with `GITSPARK_TRACE_GIT=1`) git call count /
  MAIN-thread time. Results go to `perf/results/` (git-ignored).
- `measure-desktop.ps1` — samples GitHub Desktop's process totals and parses
  its recent production-log git timings.
- `process-metrics.ps1` — sums memory/CPU across processes (`-Name
  GitHubDesktop` for Electron, `-ProcessId` for a spawned GitSpark).
- `README.md` — protocol, caveats and what each metric means.
- `BASELINE.md` — the first curated baseline (2026-12-25, this machine).

First baseline (2026-12-25, GitSpark repo, release build, 3 runs):
- startup → automation ready 257 ms, first render 270.6 ms, open repo 2414.9 ms;
- memory after open 92.6 MB private / 50.2 MB working set (one process);
- traced run: 75 git calls, **0 on MAIN**, 3.7 s total;
- GitHub Desktop fresh profile with one repo (5 processes): 455.9 MB working
  set / 341.1 MB private after ~10 s; window visible ~856 ms (single run);
- old long-lived GD instance: 579.8 / 553.9 MB — memory grows with uptime;
- default snapshot automation: 557–658 ms per command; with `lean: true`:
  34–35 ms including the 32 ms poll, so UI-thread handling is a few ms.

Done:
- opt-in `GITSPARK_TRACE_STARTUP=1` logs the first render of the app view;
- `select_tab` / `select_change` accept `lean: true` (skip snapshot) for
  latency measurements;
- a controlled GD run was taken by swapping its app-data profile (old profile
  restored afterwards); `--user-data-dir` does not isolate it.

Open gaps:
- a real frame metric: first render is still not "first frame presented";
  frame intervals / input-to-photon are not measured;
- the GD profile swap is manual and destructive until restored; a guarded script
  would make it repeatable;
- add a `ping` baseline so the 32 ms poll can be subtracted from lean timings;
- measure a small and a large repository, not only the GitSpark repo;
- GitHub Desktop's production logs only contain git operations over 1 s and
  occasional `[Timing]` action lines, so they are a qualitative cross-check,
  not a latency distribution.

## 13. GitHub Desktop-style commit, diff and keyboard interactions

**Status:** Open

Follow-ups for the commit-message and diff surfaces, plus app-wide keyboard
navigation. Use GitHub Desktop as the behavioural and visual reference where
it is sound, and platform accessibility conventions as the baseline.

### 13.1 Show the committer's avatar in the commit message block

Add the avatar of the person making the commit to the commit message block,
as GitHub Desktop does. The avatar must correspond to the committer (not a
generic placeholder or the repository owner) and update when the active
committer or repository changes. Check the layout in both themes and keep a
stable automation ID for the avatar.

### 13.2 Line- and block-level discard actions in the diff

**Status:** Open — discuss the interaction before implementing.

Allow selecting a specific line or a block of changed lines in the diff and
invoke Discard actions from its right-click context menu, as in GitHub
Desktop. Offer `Discard added line`, `Discard added lines`,
`Discard modified line`, and `Discard modified lines` as appropriate for the
selection: an added line, a modified line, a block of additions, a block of
modifications, or a mixed block containing both deletions and additions.
Define selection semantics, the exact menu labels for each case, how partial
hunks are applied to the index/working tree without touching unselected
changes, confirmation/undo behaviour, and keyboard access to the same
actions. Keyboard activation of these actions is part of 13.3.

### 13.3 Keyboard navigation and visible focus across the whole app

**Status:** Open — audit and interaction design before implementation.

Make every part of GitSpark operable without a mouse, not only the diff.
Agree on one keyboard and focus model first, then implement it through shared
primitives instead of per-screen handlers. Use platform desktop conventions
and established accessibility guidance as the acceptance bar: every
interactive control is reachable and operable, focus is always visible and
predictable, and there are no keyboard traps.

Audit first:
- Inventory every interactive surface: title and menu bar, repository tabs,
  toolbar, sidebar tabs and filter, changes/history lists, commit form and
  gear options, diff and its centre gutter/selection controls, dialogs,
  dropdowns/popovers/context menus, resizable splitters, status bar and
  update controls, window controls, settings, and the add/clone/create-repo
  flows.
- Run a keyboard-only pass through every core flow on each supported OS and
  record missing tab stops, invisible or obscured focus, traps, mouse-only
  hover actions, and overlays that do not restore focus.

Required behaviour:
- Tab order follows visual and reading order within each pane. Composite
  controls use roving focus so Tab does not step through every row; disabled
  controls are skipped. Tab/Shift+Tab cannot leave a modal dialog.
- Every focused control has a clearly visible focus indicator built from
  theme tokens, with sufficient contrast, and in both theme families and
  light/dark appearance it must remain visible against hover, active and
  selected states. It must not be clipped by a scroll container or covered by
  an overlay/splitter. The focused item scrolls into view.
- Focus survives re-renders, async updates, virtualization and tab/repo
  switches. If the focused element disappears, focus moves to a predictable
  logical neighbour instead of being lost.
- Standard keys work as expected: Enter/Space activate buttons, checkboxes,
  switches and toggles; arrows and Home/End move within menus, tabs, radio
  groups and lists; PageUp/PageDown scroll lists; Escape dismisses the
  topmost overlay. Shortcuts use platform modifiers (Ctrl on Windows/Linux,
  Cmd on macOS) and are discoverable in menus.
- Opening a menu, popover, dropdown or context menu moves focus into it;
  arrows/Home/End navigate, Enter activates, Escape closes and focus returns
  to the invoking control. Nested overlays close topmost first. The context
  menu can be opened from the focused element with the platform's
  context-menu gesture (Menu key or Shift+F10 where applicable) and anchors
  to that element; it exposes the same actions as right-click.
- Dialogs put initial focus on the first meaningful control, keep background
  content out of the tab order, and return focus to the trigger on
  close/cancel/Escape. Errors and status changes are focusable or announced
  so keyboard and screen-reader users notice them; background success or
  failure never drops focus.
- The custom menu bar is usable from the keyboard (Alt/F10 where standard,
  then arrows, Home/End, Enter/Space and Escape). Repository tabs, toolbar,
  sidebar, commit form, diff and status bar are reachable in a predictable
  order, with a documented shortcut (for example F6) to move between major
  regions. Resizable splitters are focusable and adjustable from the
  keyboard.
- Text inputs retain native editing, navigation, selection, copy/paste and
  IME behaviour. App shortcuts do not fire while typing or composing.
- Returning to the window, switching tabs/repositories, or dismissing an
  overlay restores focus to the last relevant control; timers and background
  updates never steal focus.
- Expose role, name, state/value and focus/selection through native
  accessibility APIs (UI Automation on Windows, the macOS accessibility
  APIs, AT-SPI on Linux) so keyboard focus and assistive technology agree.

Diff-specific requirements:
- Diff content is one region of this model. It has a visible focus indicator
  on the focused line or block, distinct from change selection; arrows,
  PageUp/PageDown, Home/End and Ctrl+Home/End move focus and keep it scrolled
  into view. Space/Enter toggles the focused change in line with 13.4, and
  the context-menu gesture opens the discard actions for the focused line or
  block in line with 13.2.
- After a discard or any diff refresh, focus lands on the nearest remaining
  line/block with a consistent selection instead of disappearing. The centre
  selection controls in split view are reachable and operable from the
  keyboard and never become mouse-only.

Implementation and verification:
- Extract/reuse shared focus-ring, roving-focus/list, menu/overlay and
  dialog-focus primitives following the design-system and composition rules
  in AGENTS.md; do not add per-screen keyboard hacks to `app.rs`. Keep stable
  IDs and expose focus state to the automation snapshot.
- Acceptance is a keyboard-only walkthrough of all core flows on each
  supported OS and both theme families, with no unreachable control,
  invisible/clipped/obscured focus, trap, lost focus after a state change,
  or mouse-only action. Spot-check the same flows with a native screen
  reader and document intentional shortcuts.

### 13.4 Split diff: selection controls and block selection at the centre

**Status:** Open — discuss the interaction before implementing.

Match GitHub Desktop's split diff layout. GitSpark currently shows selection
checkboxes for changes on the left and in the middle; GitHub Desktop shows a
single selection control only in the centre gutter for both columns, so the
control for left-hand changes appears on their right, at the middle. Move the
selection controls accordingly and make the centre area usable to select a
whole block of changes, not just individual lines. Preserve the existing
discard context-menu wiring and check alignment in both themes.

The centre controls must also be reachable and operable from the keyboard,
with visible focus and block selection, as part of 13.3.

## 14. "Copy file path" and "Copy relative path" do not work in context menus

**Status:** Open

The file context menu items for copying a path do not put anything on the
clipboard. Both `Copy file path` and `Copy relative path`/`Copy relative file
path` (the exact label depends on the platform) are affected. Fix them in the
Changes and commit-file context menus (`src/ui/changes_context_menu.rs`,
`src/ui/commit_file_context_menu.rs`), make sure the copied absolute path is
the full filesystem path and the relative path is relative to the repository
root with the platform's separators, and cover both actions with automation
or unit tests that read the clipboard back. Check the labels in
`src/ui/labels.rs` and keep the existing automation actions in sync.

## 15. Choose between repository tabs and GitHub Desktop's four toolbar blocks

**Status:** Implemented on `feat/gd-toolbar-layout`.

Let the user choose how the `Current repository` area is presented, as a
persisted preference:

- **GitSpark / tabs:** repository tabs are the `Current repository` area. Inside
  the active repository keep the current `Current worktree`, `Current branch`
  and `Fetch origin` controls.
- **GitHub Desktop:** replace the tabs with four blocks: `Current repository`,
  `Current worktree`, `Current branch` and `Fetch origin`. Show
  `Current worktree` only when the repository has more than one worktree.
  The `Current repository` block spans the Changes/History sidebar width, so
  it stays aligned with that sidebar when resized. The remaining blocks use
  GitHub Desktop's resizable widths instead of stretching across the rest of
  the row.

The sidebar uses the same width model in both layouts rather than a fixed
maximum: it defaults to 250px, has a 220px minimum, and its maximum is the
window width minus the space needed by the right toolbar. In Tabs that is the
existing branch + divider + network total (532px). In GitHub Desktop the
three right blocks use GitHub Desktop's resizable widths:

- worktree, branch and network default to 230px each and are resizable from
  their right edge; their minimums and maximums are derived from the space
  left after the sidebar, with worktree priority first, branch second and
  network last;
- the sidebar limit is computed from the effective widths of those right
  blocks, so a block the user widened is preserved rather than squeezed or
  clipped when the sidebar reaches its maximum; those widths are computed
  once for the window and not recomputed while the sidebar moves, so block
  boundaries do not shift at the limit;
- GD widths are CSS-like logical pixels and scale with the app zoom;
- dragging an edge stores the width, a double-click resets that block to its
  230px default (250px for the sidebar), and window resizing re-constrains the
  displayed widths without discarding the stored value.

Appearance also gets an independent **Dropdown Menus** preference:

- **Compact** keeps the existing capped picker heights (the default).
- **GitHub Desktop** makes `Current repository`, `Current worktree` and
  `Current branch` open down to the status bar, which stays visible; `Fetch
  origin` stays content-sized because it is a multi-option menu, not a foldout.
  In this mode, when Repository Display is also GitHub Desktop, the
  `Current repository` dropdown is exactly as wide as the Changes/History
  sidebar. In Tabs layout, or in Compact menu mode, it keeps its current fixed
  width. In both Compact and GitHub Desktop menu modes the `Fetch origin`
  dropdown's left edge aligns with the start of the network toolbar block
  (where `Pull origin` / `Push origin` / `Fetch origin` begins), not with the
  caret.

Appearance also gets an independent **Menu Backdrop** preference: **Off**
keeps the transparent backdrop (the default), while **GitHub Desktop** dims
the content behind any open toolbar menu. The dimming matches GitHub Desktop:
40% black in the light arm and 50% black in the dark arm.

The two representations must expose the same repository tabs, worktree,
branch and network actions with the same state, without changing the active
repository, tab order, selected worktree, branch or pending network operation
when switching. Keep the existing tabs as the default for now. Check both
layouts in light/dark themes and at narrow widths, and keep stable automation
IDs for the blocks and their menus.

## 16. Changes tab count badge has the wrong background in GitHub Desktop light theme

**Status:** Open

In GitHub Desktop's light theme the Changes tab count bubble uses
`--tab-bar-count-background-color: $gray-200` (#e1e4e8) with the normal text
color. GitSpark's Changes tab currently reuses `theme::toolbar_badge_bg()`,
whose GitHub Desktop light arm is #586069 — the toolbar ahead/behind badge
color, not the tab counter color — so the count bubble is too dark against the
light tab bar.

Add a dedicated tab-counter background token matching GitHub Desktop's light
(#e1e4e8) and dark (#444d56) values and use it for the Changes count bubble in
`render_interactive_tab_bar`. Keep `toolbar_badge_bg()` for the toolbar network
badges and tags. Check the tab headers in both themes and the light/dark arms,
including zero and 300+ counts.

## 17. Grid splitter should keep capture when the pointer overshoots a limit

**Status:** Implemented on `feat/gd-toolbar-layout`.

When a sidebar or toolbar-block splitter reaches its minimum or maximum while
the mouse button is still held, the drag must not lose focus in the now
unreachable area and must stop trying to move the boundary. Moving the pointer
back must not move the splitter immediately: the drag resumes only once the
pointer reaches the boundary position where the limit was first hit. The same
sticky-limit behavior applies to both sidebar and right toolbar-block handles,
including zoomed and Tabs layouts. Do not let the pointer overshoot produce a
jump or a dead zone after the pointer is back inside the movable range.

## 18. Toolbar dropdown corners and command-block alignment

**Status:** Implemented on `feat/gd-toolbar-layout`.

Normalize all toolbar pickers — Current repository, Current worktree, Current
branch and the command-block menu — around the Dropdown Menus preference:

In **GitHub Desktop** menu mode every toolbar picker is square: no rounded
corners anywhere. In **Compact** mode rounded corners are allowed only on the
bottom edge; top corners stay square. This applies to Current Branch as well,
which previously stayed fully square, while the other panels were rounded on
all corners.

Where a panel is rounded, clip its hover rows/backgrounds to the panel shape
so hovering an item cannot leave a small dot in a rounded corner. The command
block menu (`Fetch origin` / `Pull origin` / `Push origin`) must have its left
edge exactly aligned with the start of that block in both menu modes and both
toolbar layouts, not with its caret and not one pixel to the right. In Tabs the
vertical divider must occupy its 1px layout slot, and the Current Branch
section's 300px width must live on a plain wrapper (the section itself owns
`flex_1` and otherwise collapses to its content width), so the block position
and the dropdown anchor use the same coordinate.

## 19. Force push from the command-block menu

**Status:** Implemented on `feat/force-push` for the `Available` state. The
`Recommended` state remains for the future amend/rebase/squash/reorder work.

The command-block menu must expose GitHub Desktop's force-push behavior:

- Force push is available only for a tracked branch that has actually
  diverged from its upstream: upstream exists, `ahead > 0` and `behind > 0`.
  A branch that is only ahead or only behind must not offer it.
- In the `Available` state the main command remains `Pull <remote>` when the
  branch is behind, and the menu adds `Force push <remote>` with the
  description “Overwrite any changes on <remote> with your local changes”.
- The menu item opens a destructive confirmation dialog explaining that the
  remote history will be rewritten and collaborators will need to reset.
- The operation must use `git push --force-with-lease --follow-tags <remote>`,
  never bare `--force`; a stale remote-tracking ref must be rejected rather
  than silently overwriting unseen remote commits.
- GitHub Desktop's `Recommended` state after amending/rebasing a pushed commit
  changes the main button to `Force push <remote>` with the menu containing
  only Fetch. GitSpark does not implement amend/rebase/squash/reorder yet;
  wire that recommendation when those operations land.
