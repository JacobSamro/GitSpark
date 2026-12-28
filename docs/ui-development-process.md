# UI development process

This is the working process for UI changes after the toolbar/sidebar
investigation. It is deliberately concrete: most delays came from diagnosing
by assumption instead of reproducing the exact fixture.

## 1. Name the area before changing code

Use `docs/ui-glossary.md`. State both the container and the item, for example:

> Changes → workspace → diff list is narrow at sidebar 503, zoom 100%.

Do not start with “the right area is empty” or “the top blocks jump”. Those
phrases can describe a toolbar block, the workspace, a picker panel, or the
window edge, and they lead to different files.

## 2. Write the exact reproduction fixture

Before editing, record or construct a fixture with all fields that affect the
layout:

- window size;
- app zoom;
- `Repository Display`: Tabs or GitHub Desktop;
- `Dropdown Menus`: Compact or GitHub Desktop;
- `Menu Backdrop`;
- theme family and Light/Dark/System;
- sidebar width, and whether it is at default, minimum, maximum, or has been
  dragged past a limit;
- worktree count (one vs two or more);
- active sidebar tab: Changes, History or Stash;
- selected file/commit, if the bug is in the workspace or a diff;
- which toolbar picker is open, including hover state when corner clipping is
  involved.

Repository/workspace bugs must be tested with a real selected change, not
only the no-changes view. A narrow diff pane is invisible in the no-changes
state.

## 3. Localize before modifying

Use the cheapest observation that identifies the owning container:

1. automation snapshot for state and stable IDs;
2. a screenshot of the exact window;
3. if a width is ambiguous, temporarily color the suspected containers in a
   throwaway diagnostic build, then revert the color before committing;
4. only then change the smallest element that owns the wrong geometry.

Never ship diagnostic colors, temporary prints or test-only branches.

## 4. Verification matrix

A layout change is not verified by one happy-path screenshot. Check the
affected dimensions:

| Dimension | Minimum cases |
|---|---|
| Layout | Tabs and GitHub Desktop, unless the change is explicitly one layout only |
| Menu mode | Compact and GitHub Desktop when pickers or their corners are affected |
| Worktree count | one worktree and two or more when toolbar blocks or sidebar limits are affected |
| Sidebar | default, minimum, maximum, and dragging past the limit followed by reverse movement |
| Zoom | 100% and the highest supported zoom for toolbar width changes |
| Theme | light and dark for new tokens, hover/selection backgrounds and rounded corners |
| Workspace | no repository, no changes, Changes with a selected diff, History, Stash |
| Picker state | closed, open, hovered row; full-height and compact |
| Window | saved width, minimum window width and a wide window |

For width bugs, verify both **growth** and **shrink**: max sidebar, narrow
window, wide window, and switching from a multi-worktree repository to a
single-worktree repository.

## 5. Checks that must pass before commit

- `cargo test --bin gitspark --locked` passes.
- A pure geometry/state function has a regression test when the bug is
  formula-driven.
- Automation checks the semantic state.
- A native screenshot of the exact fixture confirms the visible result.
- The after screenshot includes the element that was previously wrong, not
  just the surrounding window.
- The final message states the fixture, what was verified, and what remains
  unverified.

## 6. Build loop and running executable

For this project the user has explicitly authorized stopping a running
`gitspark.exe` when it locks `target\debug\gitspark.exe`. Prefer closing the
existing GitSpark instance, rebuild, then relaunch it if it was open. Do not
rename the executable as the normal workaround, and do not stop unrelated
processes.

## 7. Temporary fixtures and cleanup

- Create test repositories, bare remotes and config directories only under
  `target\dsh-tmp`, named `GitSpark-UI-test-*`.
- Never use the user's real repositories or real config profile for
  destructive UI experiments.
- Keep the test window's config separate with `GITSPARK_CONFIG_DIR`.
- Remove temporary repositories, config directories, screenshots, scripts and
  logs after the check; keep only artifacts the user asked to retain.

## 8. Suggested tooling improvements

These are the next steps for reducing repeated setup time:

1. Add one reusable fixture script that creates a repository with a bare
   remote, ahead commit, selectable diff and one/two worktrees from flags.
2. Add a matrix runner that launches the debug app with a fixture config,
   opens the requested tab/picker and captures a named screenshot.
3. Keep geometry formulas in pure functions with unit tests; keep GPUI render
   code as the thin consumer.
4. For GPUI screenshot tooling failures, capture only a self-created test
   window; never capture the user's running application.
5. Record failed hypotheses in the PR or plan. A wrong hypothesis in the
   history is cheaper than repeating it in the next session.
