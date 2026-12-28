use crate::models::RemoteModelOption;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SidebarTab {
    /// A repository opens on Changes: the reason to open one is usually to
    /// see what is uncommitted.
    #[default]
    Changes,
    History,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    Remote,
    IgnoredFiles,
    Git,
    Ai,
    Appearance,
    Integrations,
}

impl SettingsSection {
    pub fn is_repository_settings(self) -> bool {
        matches!(self, Self::Remote | Self::IgnoredFiles | Self::Git)
    }

    pub fn is_global_settings(self) -> bool {
        matches!(
            self,
            Self::Git | Self::Ai | Self::Appearance | Self::Integrations
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RepositoryDisplay {
    #[default]
    Tabs,
    GitHubDesktop,
}

impl RepositoryDisplay {
    pub fn as_str(self) -> &'static str {
        match self {
            RepositoryDisplay::Tabs => "tabs",
            RepositoryDisplay::GitHubDesktop => "github-desktop",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "github-desktop" => RepositoryDisplay::GitHubDesktop,
            _ => RepositoryDisplay::Tabs,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MenuDisplay {
    #[default]
    Compact,
    GitHubDesktop,
}

impl MenuDisplay {
    pub fn as_str(self) -> &'static str {
        match self {
            MenuDisplay::Compact => "compact",
            MenuDisplay::GitHubDesktop => "github-desktop",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "github-desktop" => MenuDisplay::GitHubDesktop,
            _ => MenuDisplay::Compact,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MenuBackdrop {
    #[default]
    Off,
    GitHubDesktop,
}

impl MenuBackdrop {
    pub fn as_str(self) -> &'static str {
        match self {
            MenuBackdrop::Off => "off",
            MenuBackdrop::GitHubDesktop => "github-desktop",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "github-desktop" => MenuBackdrop::GitHubDesktop,
            _ => MenuBackdrop::Off,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MainTab {
    Workspace,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BranchSelectorMode {
    Switch,
    Merge,
    Rebase,
    Compare,
}

#[derive(Clone)]
pub enum OpenRouterModelsState {
    Idle,
    Loading,
    Ready(Vec<RemoteModelOption>),
    Error(String),
}

/// Which dialog is currently showing (at most one).
#[derive(Clone, PartialEq)]
pub enum ActiveDialog {
    None,
    CreateBranch,
    DiscardChanges {
        paths: Vec<String>,
    },
    #[allow(dead_code)]
    StashAndSwitch {
        target_branch: String,
        error: Option<String>,
    },
    RenameBranch {
        old_name: String,
    },
    DeleteBranch {
        branch_name: String,
    },
    CreateTag {
        target_oid: String,
    },
    ChooseTagToDelete {
        target_oid: String,
    },
    DeleteTag {
        tag_name: String,
    },
    ResetToCommit {
        target_oid: String,
    },
    CreateRepository,
    CloneRepository,
    StashChanges,
    DiscardStash,
    PublishRepository,
    ForcePush,
    About,
}

impl Default for ActiveDialog {
    fn default() -> Self {
        Self::None
    }
}

pub struct NavState {
    #[allow(dead_code)]
    pub main_tab: MainTab,
    pub sidebar_tab: SidebarTab,
    pub show_settings: bool,
    pub settings_scope: SettingsScope,
    pub show_repo_selector: bool,
    pub show_worktree_selector: bool,
    pub show_branch_selector: bool,
    pub show_network_dropdown: bool,
    pub show_diff_options_menu: bool,
    pub change_context_menu: Option<ChangeContextMenuState>,
    pub settings_section: SettingsSection,
    pub branch_selector_mode: BranchSelectorMode,
    pub active_dialog: ActiveDialog,
    pub diff_options: DiffViewOptions,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChangeContextMenuState {
    pub path: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsScope {
    Global,
    Repository,
}

impl SettingsScope {
    pub fn default_section(self) -> SettingsSection {
        match self {
            Self::Global => SettingsSection::Git,
            Self::Repository => SettingsSection::Remote,
        }
    }

    pub fn normalize_section(self, section: SettingsSection) -> SettingsSection {
        match self {
            Self::Global if section.is_global_settings() => section,
            Self::Repository if section.is_repository_settings() => section,
            _ => self.default_section(),
        }
    }
}

impl Default for NavState {
    fn default() -> Self {
        Self {
            main_tab: MainTab::Workspace,
            sidebar_tab: SidebarTab::Changes,
            show_settings: false,
            settings_scope: SettingsScope::Global,
            show_repo_selector: false,
            show_worktree_selector: false,
            show_branch_selector: false,
            show_network_dropdown: false,
            show_diff_options_menu: false,
            change_context_menu: None,
            settings_section: SettingsSection::Git,
            branch_selector_mode: BranchSelectorMode::Switch,
            active_dialog: ActiveDialog::None,
            diff_options: DiffViewOptions::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiffViewOptions {
    pub hide_whitespace_changes: bool,
    pub show_side_by_side: bool,
}

#[derive(Clone, Copy, Default)]
pub struct ChangeFilterOptions {
    #[allow(dead_code)]
    pub included_in_commit: bool,
    #[allow(dead_code)]
    pub excluded_from_commit: bool,
    #[allow(dead_code)]
    pub new_files: bool,
    #[allow(dead_code)]
    pub modified_files: bool,
    #[allow(dead_code)]
    pub deleted_files: bool,
}

impl ChangeFilterOptions {
    #[allow(dead_code)]
    pub fn active_count(self) -> usize {
        [
            self.included_in_commit,
            self.excluded_from_commit,
            self.new_files,
            self.modified_files,
            self.deleted_files,
        ]
        .into_iter()
        .filter(|active| *active)
        .count()
    }
}

pub struct FilterState {
    #[allow(dead_code)]
    pub filter_text: String,
    #[allow(dead_code)]
    pub change_filters: ChangeFilterOptions,
    pub repo_filter_text: String,
    pub worktree_filter_text: String,
    pub branch_filter_text: String,
    pub openrouter_model_filter: String,
    pub openrouter_models: OpenRouterModelsState,
}

impl Default for FilterState {
    fn default() -> Self {
        Self {
            filter_text: String::new(),
            change_filters: ChangeFilterOptions::default(),
            repo_filter_text: String::new(),
            worktree_filter_text: String::new(),
            branch_filter_text: String::new(),
            openrouter_model_filter: String::new(),
            openrouter_models: OpenRouterModelsState::Idle,
        }
    }
}

pub struct MessageState {
    pub status_message: String,
    pub error_message: String,
    pub toast: Option<ToastState>,
    next_toast_id: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToastState {
    pub message: String,
    pub id: u64,
}

impl MessageState {
    pub fn new(status: &str, error: String) -> Self {
        Self {
            status_message: status.to_string(),
            error_message: error,
            toast: None,
            next_toast_id: 0,
        }
    }

    /// Allocates the next toast id, so a delayed auto-dismiss only clears
    /// the toast it was scheduled for, not one shown after it.
    pub fn next_toast_id(&mut self) -> u64 {
        self.next_toast_id += 1;
        self.next_toast_id
    }
}

impl Default for MessageState {
    fn default() -> Self {
        Self {
            status_message: "Open a repository to get started.".to_string(),
            error_message: String::new(),
            toast: None,
            next_toast_id: 0,
        }
    }
}
