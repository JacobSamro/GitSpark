# UI glossary

Use these names in issues, plans, PR descriptions and agent prompts. When a
screen area is ambiguous, name the **container** and the **item inside it**
separately, for example “the sidebar Changes list” or “the toolbar Current
Branch block”, instead of “the left area” or “the right block”.

## Layout map

```text
window chrome: menu bar + repository tab strip (Tabs layout)
┌─────────────────────────────────────────────────────────────────────┐
│ Repository block │ Worktree block │ Branch block │ Command block     │  toolbar
├──────────────────┴──────────────────────────────────────────────────┤
│ Sidebar (left column)            │ Workspace (right column)          │
│  sidebar tab bar                 │  commit detail header (History)   │
│  changed-file list / history     │  file-list panel (History/Stash)  │
│  commit form                     │  diff header                      │
│  undo block                      │  diff list / empty state          │
├──────────────────────────────────┴──────────────────────────────────┤
│ Status bar                                                           │
└─────────────────────────────────────────────────────────────────────┘
```

The toolbar has four **blocks**, not one undifferentiated “top bar”. Only the
toolbar exists above the sidebar/workspace split; the **workspace** begins
below the toolbar and is where diff content is rendered.

## Canonical terms

| Canonical term (EN) | Russian | GitHub Desktop reference | GitSpark code anchor | Meaning / exclusions |
|---|---|---|---|---|
| Repository Display | Режим отображения репозитория | Repository display preference; `RepositoryDropdown` for the repository control | `RepositoryDisplay` in `src/ui/ui_state.rs`; `render_repository_section`, `render_toolbar_parts`, `render_gd_toolbar_parts` in `src/ui/app/ui_shell.rs` | The **setting** that chooses `Tabs` or `GitHub Desktop`. It is not a toolbar block. |
| Tabs layout | Раскладка Tabs | No direct GD equivalent; uses the repository tab strip | `render_toolbar_parts`, `repo_tab_bar::render_if_needed` | Repository tabs plus the existing toolbar blocks. The left block is the worktree block; the right blocks are branch and command. |
| GitHub Desktop layout | Раскладка GitHub Desktop | GitHub Desktop toolbar layout | `render_gd_toolbar_parts` in `src/ui/app/ui_shell.rs` | Repository, worktree, branch and command blocks across the top. |
| Window chrome | Оконная рамка/шапка | Application menu/title area | `src/ui/titlebar.rs`, `render` in `src/ui/app/ui_shell.rs` | Menu bar plus repository tab strip. Not the toolbar. |
| Repository tab strip | Полоса вкладок репозиториев | Repository tabs (GD has no direct equivalent in this form) | `src/ui/repo_tab_bar.rs`, `chrome` in `render` | Tabs that switch repositories in Tabs layout. Not the Changes/History tabs. |
| Toolbar row | Строка toolbar | `Toolbar` | `src/ui/toolbar.rs`; `render_toolbar_parts`, `render_gd_toolbar_parts` | The horizontal row of blocks below the window chrome. |
| Repository block | Блок текущего репозитория | Repository `ToolbarDropdown` / `RepositoryDropdown` | `render_repository_section`, id `section-repo` | The leftmost toolbar block. It spans the sidebar width in GitHub Desktop layout. |
| Current Worktree block | Блок текущего worktree | `WorktreeDropdown` / worktree toolbar button | `render_worktree_section`, id `section-worktree` | Hidden when the repository has one worktree in GitHub Desktop layout. Its dropdown is the worktree **picker**. |
| Current Branch block | Блок текущей ветки | `BranchDropdown` / branch toolbar button | `render_branch_section`, id `section-branch` | Shows the current branch and opens the branch **picker**. |
| Command block | Блок команд | `PushPullButton` plus `PushPullButtonDropDown` | `render_network_section`, id `section-network`; automation id `toolbar-fetch-origin` | The block containing `Fetch origin`, `Pull origin`, `Push origin` or `Publish branch`, plus its disclosure caret. This is the project term for the network action block. |
| Command-block disclosure caret | Стрелка раскрытия блока команд | `PushPullButtonDropDown` arrow button (`toolbar-dropdown-arrow-button`) | `network_caret` in `render_network_parts`; `has_network_dropdown` in `render_network_section` | The caret is shown only when the active `NetworkAction` is `Pull`, `Push` or `PublishBranch`; it is absent for `Fetch` and `PublishRepository`. It points down when closed and up when the menu is open. Clicking it toggles the command-block menu; clicking the primary action runs that action. |
| Sidebar | Сайдбар / левая колонка | Repository sidebar | `render_sidebar_interactive` in `src/ui/sidebar.rs` | The left column below the toolbar. Contains Changes/History tabs, the file/history list, commit form and undo block. |
| Sidebar tab bar | Панель вкладок сайдбара | Sidebar tabs | `render_interactive_tab_bar` in `src/ui/sidebar.rs` | `Changes` and `History` tabs. Not repository tabs. |
| Changes list | Список изменений | Changed files list | sidebar content in `src/ui/sidebar.rs` | The changed-file list in the Changes tab. |
| History list | Список истории | History/commit list | sidebar content in `src/ui/sidebar.rs` | The commit list in the History tab. |
| Commit form | Форма коммита | Commit summary/description form | `render_commit_form_interactive` in `src/ui/app/ui_shell.rs` | Summary/description and commit button at the bottom of Changes. |
| Workspace | Рабочая область / правая колонка | Repository content / diff area | `render_workspace` in `src/ui/app/ui_shell.rs`; `src/ui/workspace.rs` | The right column below the toolbar. Contains diff content and, in History/Stash, the file-list panel. It is not the toolbar. |
| File-list panel | Панель списка файлов | Changed-files/commit file list | `render_commit_file_list`; History/Stash `h_resizable("workspace-panels")` | The optional file list beside the diff in History and Stash. It does not exist in Changes. |
| Diff header | Заголовок diff | Diff header | `render_diff_header` in `src/ui/workspace.rs` | The file-name bar and diff-options controls. |
| Diff list | Список строк diff | Diff viewer/list | `render_workspace` / `diff_list_*` handles in `src/ui/workspace.rs` | The virtualized diff rows. It should fill the available workspace width. |
| Empty state / suggestion cards | Пустое состояние / карточки подсказок | No-changes view | `render_no_changes_state`, `render_no_repository_state` | The workspace content when there is nothing to diff. |
| Splitter | Разделитель / resize handle | `Resizable` / `ResizeHandle` | `h_resizable`, `render_gd_resize_handle` | The draggable boundary between sidebar and workspace or between toolbar blocks. Not a decorative divider. |
| Picker overlay | Панель выбора / выпадашка | `ToolbarDropdown` foldout | `render_toolbar_selector_overlay` in `src/ui/app/ui_shell.rs`; `render_*_selector_panel` | The open layer under a toolbar block: repository picker, worktree picker, branch picker or command-block menu. |
| Foldout | Полноэкранная выпадашка | `ToolbarDropdownStyle.Foldout` | `open_menu_full_height` / `MenuDisplay::GitHubDesktop` | GitHub Desktop menu mode: picker extends down to the status bar. |
| Command-block menu | Меню блока команд | `PushPullButtonDropDown`; `ToolbarDropdown` with `ToolbarDropdownStyle.MultiOption` | `render_network_dropdown_panel`; `nav.show_network_dropdown` | The menu opened by the command block's disclosure caret. It contains `Fetch origin` plus the additional network commands. Do not call it “доп. меню”, “Fetch origin button” or “dropdown arrow”: Fetch origin is the primary action; the caret opens the menu. |
| Backdrop / scrim | Затемнение / backdrop | `--overlay-background-color` scrim | `menu_backdrop_color`, `render_toolbar_selector_overlay` | The dim layer behind an open picker, controlled by `Menu Backdrop`. |
| Status bar | Статус-бар | Status bar | `render_status_bar` in `src/ui/app/ui_shell.rs` | The 26px bottom bar. It must remain visible below full-height pickers. |

## Words to avoid in issue reports

| Ambiguous phrase | Replace with |
|---|---|
| “top blocks” | Name the exact toolbar block: Repository, Current Worktree, Current Branch, or Command. |
| “right block” | Say “command block”, “workspace”, “file-list panel” or whichever container is meant. |
| “dropdown/menu” without a target | Say “repository picker”, “worktree picker”, “branch picker” or “command-block menu”. |
| “additional menu” | “command-block menu”. |
| “empty area” | Say “free space in the toolbar”, “workspace body below diff” or “empty state”; include whether it is above or below the toolbar. |
| “arrow” | “caret/disclosure arrow” of the named block or picker. |
| “right pane is clipped” | Say whether the toolbar block, diff header, diff rows or file-list panel is narrow/clipped. |

## Naming rule for new UI

Prefer the GitHub Desktop component name when the concept exists there, and
record the GitSpark anchor next to it in this table. If no GD name exists, use
the smallest container name plus the item name, for example “sidebar Changes
list” or “History file-list panel”, rather than an adjective-only label.
