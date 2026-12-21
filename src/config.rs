//! Configuration system for lsr

use anyhow::Result;
use config::{Config, Environment, File};
use dirs::config_dir;
use pdqsort::sort_by;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LsrConfig {
    /// Built-in theme name (`theme = "gruvbox"` in the config file, or
    /// `LSR_THEME=gruvbox`). The CLI `--theme` flag wins over this.
    #[serde(default)]
    pub theme: String,

    /// Display settings
    #[serde(default)]
    pub display: DisplayConfig,

    /// Output format settings
    #[serde(default)]
    pub format: FormatConfig,

    /// Icon settings
    #[serde(default)]
    pub icons: IconsConfig,

    /// Color settings
    #[serde(default)]
    pub colors: ColorsConfig,

    /// Git settings
    #[serde(default)]
    pub git: GitConfig,

    /// Per-directory overrides
    #[serde(default)]
    pub per_directory: HashMap<String, PerDirectoryConfig>,

    /// Custom icon mappings (extension or filename -> icon)
    #[serde(default)]
    pub custom_icons: HashMap<String, String>,

    /// Custom column definitions
    #[serde(default)]
    pub custom_columns: HashMap<String, CustomColumn>,
}

/// Display settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfig {
    /// Show icons: auto, always, never
    #[serde(default = "default_auto")]
    pub icons: String,

    /// Color output: auto, always, never
    #[serde(default = "default_auto")]
    pub color: String,

    /// Human readable sizes
    #[serde(default = "default_true")]
    pub human_readable: bool,

    /// Show git status
    #[serde(default = "default_false")]
    pub show_git: bool,

    /// Group directories first
    #[serde(default = "default_true")]
    pub group_dirs_first: bool,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            icons: "auto".to_string(),
            color: "auto".to_string(),
            human_readable: true,
            show_git: false,
            group_dirs_first: true,
        }
    }
}

/// Output format settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormatConfig {
    /// Default format: default, long, tree, json, csv
    #[serde(default = "default_format")]
    pub default: String,

    /// Time style: iso, locale, relative, full
    #[serde(default = "default_time_style")]
    pub time_style: String,

    /// Tree depth limit
    #[serde(default = "default_depth")]
    pub depth: usize,

    /// Max entries before tree view falls back to regular listing
    #[serde(default = "default_tree_max_entries")]
    pub tree_max_entries: usize,
}

impl Default for FormatConfig {
    fn default() -> Self {
        Self {
            default: "default".to_string(),
            time_style: "locale".to_string(),
            depth: usize::MAX,
            tree_max_entries: 100,
        }
    }
}

/// Icon settings
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IconsConfig {
    /// Custom icon theme name
    #[serde(default)]
    pub theme: String,
}

/// Color settings (truecolor hex)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ColorsConfig {
    /// Directory color
    #[serde(default)]
    pub dir: Option<String>,

    /// Executable file color
    #[serde(default)]
    pub exec: Option<String>,

    /// Symlink color
    #[serde(default)]
    pub symlink: Option<String>,

    /// Regular file color
    #[serde(default)]
    pub file: Option<String>,

    /// Git modified
    #[serde(default)]
    pub git_modified: Option<String>,

    /// Git added
    #[serde(default)]
    pub git_added: Option<String>,

    /// Git deleted
    #[serde(default)]
    pub git_deleted: Option<String>,

    /// Git untracked
    #[serde(default)]
    pub git_untracked: Option<String>,

    /// Git ignored
    #[serde(default)]
    pub git_ignored: Option<String>,

    /// Git renamed
    #[serde(default)]
    pub git_renamed: Option<String>,

    /// Git conflicted
    #[serde(default)]
    pub git_conflicted: Option<String>,

    /// Permissions column color (falls back to per-filetype colors when unset)
    #[serde(default)]
    pub perms: Option<String>,

    /// Size column color
    #[serde(default)]
    pub size: Option<String>,

    /// Date column color
    #[serde(default)]
    pub date: Option<String>,
}

/// Git settings
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GitConfig {
    /// Show ignored files
    #[serde(default)]
    pub show_ignored: bool,

    /// Show untracked files
    #[serde(default = "default_true")]
    pub show_untracked: bool,
}

/// Per-directory configuration override
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PerDirectoryConfig {
    /// Format override
    #[serde(default)]
    pub format: Option<String>,

    /// Depth override for tree
    #[serde(default)]
    pub depth: Option<usize>,

    /// Icons override
    #[serde(default)]
    pub icons: Option<String>,

    /// Color override
    #[serde(default)]
    pub color: Option<String>,

    /// Human readable override
    #[serde(default)]
    pub human_readable: Option<bool>,

    /// Show git override
    #[serde(default)]
    pub show_git: Option<bool>,

    /// Sort override
    #[serde(default)]
    pub sort: Option<String>,

    /// Reverse sort override
    #[serde(default)]
    pub reverse: Option<bool>,
}

/// Custom column definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomColumn {
    /// Column name
    pub name: String,

    /// Source: "shell" (command), "field" (builtin), "wasm" (plugin)
    #[serde(default = "default_source")]
    pub source: String,

    /// Command or field name
    pub value: String,

    /// Width hint
    #[serde(default)]
    pub width: Option<usize>,
}

/// Built-in themes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub display: Option<DisplayConfig>,
    pub format: Option<FormatConfig>,
    pub icons: Option<IconsConfig>,
    pub colors: Option<ColorsConfig>,
    pub git: Option<GitConfig>,
}

impl LsrConfig {
    /// Load configuration from all sources
    pub fn load(cli_theme: Option<&str>, cli_config_file: Option<&Path>) -> Result<Self> {
        let mut builder = Config::builder()
            // Start with defaults
            .set_default("display.icons", "auto")?
            .set_default("display.color", "auto")?
            .set_default("display.human_readable", true)?
            .set_default("display.show_git", false)?
            .set_default("display.group_dirs_first", true)?
            .set_default("format.default", "default")?
            .set_default("format.time_style", "locale")?
            .set_default("format.depth", i64::MAX)?
            .set_default("git.show_ignored", false)?
            .set_default("git.show_untracked", true)?;

        // Load user config file (or custom path)
        let config_path = cli_config_file
            .map(|p| p.to_path_buf())
            .or_else(Self::user_config_path);

        if let Some(path) = config_path {
            if path.exists() {
                builder = builder.add_source(File::from(path).required(false));
            }
        }

        // Load project-local config (.lsr.toml in current dir or parents)
        if let Some(project_config) = Self::find_project_config() {
            builder = builder.add_source(File::from(project_config).required(false));
        }

        // Environment variables (LSR_DISPLAY__ICONS=always, etc.)
        builder = builder.add_source(
            Environment::with_prefix("LSR")
                // `LSR_DISPLAY__ICONS`: one `_` after the prefix, `__` between
                // nested sections.
                .prefix_separator("_")
                .separator("__")
                .try_parsing(true),
        );

        let mut config: LsrConfig = builder.build()?.try_deserialize()?;

        // Apply a built-in theme: the CLI flag wins, then `theme = "..."` from
        // the config file or LSR_THEME. Applied after loading config, so it
        // overrides file/env settings — except CLI flags, which win over both.
        let theme_name = cli_theme.map(str::to_string).or_else(|| {
            if config.theme.is_empty() {
                None
            } else {
                Some(config.theme.clone())
            }
        });

        if let Some(theme_name) = theme_name {
            let themes = Self::builtin_themes();
            match themes.get(&theme_name) {
                Some(theme) => config.apply_theme(theme),
                // An unknown theme from the config file would otherwise be
                // silently ignored — the same rule the CLI flag follows.
                None => {
                    let mut names: Vec<&str> = themes.keys().map(String::as_str).collect();
                    names.sort_unstable();
                    anyhow::bail!(
                        "unknown theme '{}'; available themes: {}",
                        theme_name,
                        names.join(", ")
                    );
                }
            }
        }

        Ok(config)
    }

    /// Get user config directory path
    fn user_config_path() -> Option<PathBuf> {
        config_dir().map(|dir| dir.join("lsr").join("config.toml"))
    }

    /// Find project-local .lsr.toml (current dir or parents)
    fn find_project_config() -> Option<PathBuf> {
        let mut current = std::env::current_dir().ok()?;
        loop {
            let config_path = current.join(".lsr.toml");
            if config_path.exists() {
                return Some(config_path);
            }
            if !current.pop() {
                break;
            }
        }
        None
    }

    /// Get effective config for a specific path (merges per-directory overrides)
    pub fn for_path(&self, path: &Path) -> EffectiveConfig {
        let mut effective = EffectiveConfig::from_base(self);

        // Apply matching overrides, most specific pattern last so it wins.
        let mut matches: Vec<(&String, &PerDirectoryConfig)> = self
            .per_directory
            .iter()
            .filter(|(pattern, _)| Self::match_path(path, pattern))
            .collect();
        sort_by(&mut matches, |(a, _), (b, _)| {
            Self::pattern_specificity(a)
                .cmp(&Self::pattern_specificity(b))
                .then_with(|| a.cmp(b))
        });

        for (_, override_config) in matches {
            effective.apply_override(override_config);
        }

        effective
    }

    /// Number of literal (non-wildcard) characters in a glob pattern.
    fn pattern_specificity(pattern: &str) -> usize {
        pattern.chars().filter(|c| *c != '*' && *c != '?').count()
    }

    /// Match path against a glob pattern.
    ///
    /// Supports `~` at the start, `*` (any characters except `/`),
    /// `**` (any characters including `/`) and `?` (one character except `/`).
    fn match_path(path: &Path, pattern: &str) -> bool {
        let expanded = match pattern.strip_prefix('~') {
            Some(rest) => {
                let home = dirs::home_dir().unwrap_or_default();
                format!("{}{}", home.to_string_lossy(), rest)
            }
            None => pattern.to_string(),
        };

        // Trailing slashes do not change the directory being matched.
        let expanded = expanded.trim_end_matches('/');
        let pattern = if expanded.is_empty() { "/" } else { expanded };

        let path = Self::absolute_lexical(path);
        let path_str = path.to_string_lossy();

        regex::Regex::new(&Self::glob_to_regex(pattern))
            .map(|re| re.is_match(&path_str))
            .unwrap_or(false)
    }

    /// Make a path absolute without touching the filesystem (resolves `.`/`..`).
    fn absolute_lexical(path: &Path) -> PathBuf {
        let absolute = if path.is_absolute() {
            path.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(path)
        };

        let mut normalized = PathBuf::new();
        for component in absolute.components() {
            match component {
                Component::CurDir => {}
                Component::ParentDir => {
                    normalized.pop();
                }
                other => normalized.push(other.as_os_str()),
            }
        }
        normalized
    }

    /// Convert a glob pattern into an anchored regular expression.
    fn glob_to_regex(pattern: &str) -> String {
        let mut re = String::from("^");
        let chars: Vec<char> = pattern.chars().collect();
        let mut i = 0;

        while i < chars.len() {
            match chars[i] {
                '*' => {
                    if i + 1 < chars.len() && chars[i + 1] == '*' {
                        re.push_str(".*");
                        i += 1;
                    } else {
                        re.push_str("[^/]*");
                    }
                }
                '?' => re.push_str("[^/]"),
                c => {
                    if "\\^$.|+()[]{}".contains(c) {
                        re.push('\\');
                    }
                    re.push(c);
                }
            }
            i += 1;
        }

        re.push('$');
        re
    }

    /// Get available built-in themes
    pub fn builtin_themes() -> HashMap<String, Theme> {
        let mut themes = HashMap::new();

        // Default theme - developer-friendly
        themes.insert(
            "default".to_string(),
            Theme {
                name: "default".to_string(),
                display: Some(DisplayConfig {
                    icons: "always".to_string(),
                    color: "always".to_string(),
                    human_readable: true,
                    show_git: true,
                    group_dirs_first: true,
                }),
                format: Some(FormatConfig {
                    default: "long".to_string(),
                    time_style: "iso".to_string(),
                    depth: 3,
                    tree_max_entries: 200,
                }),
                icons: Some(IconsConfig {
                    theme: "nerd".to_string(),
                }),
                colors: Some(ColorsConfig {
                    dir: Some("#5fafff".to_string()),
                    exec: Some("#5fd75f".to_string()),
                    symlink: Some("#af5fff".to_string()),
                    file: Some("#d0d0d0".to_string()),
                    git_modified: Some("#fac200".to_string()),
                    git_added: Some("#5fd75f".to_string()),
                    git_deleted: Some("#ff5f5f".to_string()),
                    git_untracked: Some("#ffaf00".to_string()),
                    git_ignored: Some("#606060".to_string()),
                    git_renamed: Some("#5fafff".to_string()),
                    git_conflicted: Some("#ff00ff".to_string()),
                    perms: None,
                    size: None,
                    date: None,
                }),
                git: Some(GitConfig {
                    show_ignored: true,
                    show_untracked: true,
                }),
            },
        );

        // Minimal theme
        themes.insert(
            "minimal".to_string(),
            Theme {
                name: "minimal".to_string(),
                display: Some(DisplayConfig {
                    icons: "never".to_string(),
                    color: "never".to_string(),
                    human_readable: false,
                    show_git: false,
                    group_dirs_first: false,
                }),
                format: Some(FormatConfig {
                    default: "default".to_string(),
                    time_style: "locale".to_string(),
                    depth: 1,
                    tree_max_entries: 100,
                }),
                icons: Some(IconsConfig::default()),
                colors: None,
                git: Some(GitConfig {
                    show_ignored: false,
                    show_untracked: false,
                }),
            },
        );

        // Tokyo Night
        themes.insert(
            "tokyo-night".to_string(),
            Theme {
                name: "tokyo-night".to_string(),
                display: Some(DisplayConfig {
                    icons: "always".to_string(),
                    color: "always".to_string(),
                    human_readable: true,
                    show_git: true,
                    group_dirs_first: true,
                }),
                format: Some(FormatConfig {
                    default: "tree".to_string(),
                    time_style: "iso".to_string(),
                    depth: 3,
                    tree_max_entries: 300,
                }),
                icons: Some(IconsConfig {
                    theme: "nerd".to_string(),
                }),
                colors: Some(ColorsConfig {
                    dir: Some("#7aa2f7".to_string()),
                    exec: Some("#9ece6a".to_string()),
                    symlink: Some("#bb9af7".to_string()),
                    file: Some("#a9b1d6".to_string()),
                    git_modified: Some("#e0af68".to_string()),
                    git_added: Some("#9ece6a".to_string()),
                    git_deleted: Some("#f7768e".to_string()),
                    git_untracked: Some("#ff9e64".to_string()),
                    git_ignored: Some("#565f89".to_string()),
                    git_renamed: Some("#7aa2f7".to_string()),
                    git_conflicted: Some("#f7768e".to_string()),
                    perms: Some("#565f89".to_string()),
                    size: Some("#9ece6a".to_string()),
                    date: Some("#7aa2f7".to_string()),
                }),
                git: Some(GitConfig {
                    show_ignored: true,
                    show_untracked: true,
                }),
            },
        );

        // Catppuccin Mocha
        themes.insert(
            "catppuccin-mocha".to_string(),
            Theme {
                name: "catppuccin-mocha".to_string(),
                display: Some(DisplayConfig {
                    icons: "always".to_string(),
                    color: "always".to_string(),
                    human_readable: true,
                    show_git: true,
                    group_dirs_first: true,
                }),
                format: Some(FormatConfig {
                    default: "tree".to_string(),
                    time_style: "iso".to_string(),
                    depth: 3,
                    tree_max_entries: 300,
                }),
                icons: Some(IconsConfig {
                    theme: "nerd".to_string(),
                }),
                colors: Some(ColorsConfig {
                    dir: Some("#89b4fa".to_string()),
                    exec: Some("#a6e3a1".to_string()),
                    symlink: Some("#f5c2e7".to_string()),
                    file: Some("#cdd6f4".to_string()),
                    git_modified: Some("#f9e2af".to_string()),
                    git_added: Some("#a6e3a1".to_string()),
                    git_deleted: Some("#f38ba8".to_string()),
                    git_untracked: Some("#fab387".to_string()),
                    git_ignored: Some("#6c7086".to_string()),
                    git_renamed: Some("#89b4fa".to_string()),
                    git_conflicted: Some("#f38ba8".to_string()),
                    perms: Some("#6c7086".to_string()),
                    size: Some("#a6e3a1".to_string()),
                    date: Some("#89b4fa".to_string()),
                }),
                git: Some(GitConfig {
                    show_ignored: true,
                    show_untracked: true,
                }),
            },
        );

        // Gruvbox
        themes.insert(
            "gruvbox".to_string(),
            Theme {
                name: "gruvbox".to_string(),
                display: Some(DisplayConfig {
                    icons: "always".to_string(),
                    color: "always".to_string(),
                    human_readable: true,
                    show_git: true,
                    group_dirs_first: true,
                }),
                format: Some(FormatConfig {
                    default: "tree".to_string(),
                    time_style: "iso".to_string(),
                    depth: 3,
                    tree_max_entries: 300,
                }),
                icons: Some(IconsConfig {
                    theme: "nerd".to_string(),
                }),
                colors: Some(ColorsConfig {
                    dir: Some("#83a598".to_string()),
                    exec: Some("#b8bb26".to_string()),
                    symlink: Some("#d3869b".to_string()),
                    file: Some("#ebdbb2".to_string()),
                    git_modified: Some("#fabd2f".to_string()),
                    git_added: Some("#b8bb26".to_string()),
                    git_deleted: Some("#fb4934".to_string()),
                    git_untracked: Some("#fe8019".to_string()),
                    git_ignored: Some("#928374".to_string()),
                    git_renamed: Some("#83a598".to_string()),
                    git_conflicted: Some("#fb4934".to_string()),
                    perms: Some("#928374".to_string()),
                    size: Some("#b8bb26".to_string()),
                    date: Some("#83a598".to_string()),
                }),
                git: Some(GitConfig {
                    show_ignored: true,
                    show_untracked: true,
                }),
            },
        );

        // Rose Pine
        themes.insert(
            "rose-pine".to_string(),
            Theme {
                name: "rose-pine".to_string(),
                display: Some(DisplayConfig {
                    icons: "always".to_string(),
                    color: "always".to_string(),
                    human_readable: true,
                    show_git: true,
                    group_dirs_first: true,
                }),
                format: Some(FormatConfig {
                    default: "tree".to_string(),
                    time_style: "iso".to_string(),
                    depth: 3,
                    tree_max_entries: 300,
                }),
                icons: Some(IconsConfig {
                    theme: "nerd".to_string(),
                }),
                colors: Some(ColorsConfig {
                    dir: Some("#9ccfd8".to_string()),
                    exec: Some("#31748f".to_string()),
                    symlink: Some("#c4a7e7".to_string()),
                    file: Some("#e0def4".to_string()),
                    git_modified: Some("#f6c177".to_string()),
                    git_added: Some("#31748f".to_string()),
                    git_deleted: Some("#eb6f92".to_string()),
                    git_untracked: Some("#f6c177".to_string()),
                    git_ignored: Some("#6e6a86".to_string()),
                    git_renamed: Some("#9ccfd8".to_string()),
                    git_conflicted: Some("#eb6f92".to_string()),
                    perms: Some("#6e6a86".to_string()),
                    size: Some("#9ccfd8".to_string()),
                    date: Some("#c4a7e7".to_string()),
                }),
                git: Some(GitConfig {
                    show_ignored: true,
                    show_untracked: true,
                }),
            },
        );

        // One Dark (Atom)
        themes.insert(
            "onedark".to_string(),
            Theme {
                name: "onedark".to_string(),
                display: Some(DisplayConfig {
                    icons: "always".to_string(),
                    color: "always".to_string(),
                    human_readable: true,
                    show_git: true,
                    group_dirs_first: true,
                }),
                format: Some(FormatConfig {
                    default: "tree".to_string(),
                    time_style: "iso".to_string(),
                    depth: 3,
                    tree_max_entries: 300,
                }),
                icons: Some(IconsConfig {
                    theme: "nerd".to_string(),
                }),
                colors: Some(ColorsConfig {
                    dir: Some("#61afef".to_string()),
                    exec: Some("#98c379".to_string()),
                    symlink: Some("#c678dd".to_string()),
                    file: Some("#abb2bf".to_string()),
                    git_modified: Some("#e5c07b".to_string()),
                    git_added: Some("#98c379".to_string()),
                    git_deleted: Some("#e06c75".to_string()),
                    git_untracked: Some("#d19a66".to_string()),
                    git_ignored: Some("#5c6370".to_string()),
                    git_renamed: Some("#61afef".to_string()),
                    git_conflicted: Some("#e06c75".to_string()),
                    perms: Some("#5c6370".to_string()),
                    size: Some("#98c379".to_string()),
                    date: Some("#61afef".to_string()),
                }),
                git: Some(GitConfig {
                    show_ignored: true,
                    show_untracked: true,
                }),
            },
        );

        // Dracula
        themes.insert(
            "dracula".to_string(),
            Theme {
                name: "dracula".to_string(),
                display: Some(DisplayConfig {
                    icons: "always".to_string(),
                    color: "always".to_string(),
                    human_readable: true,
                    show_git: true,
                    group_dirs_first: true,
                }),
                format: Some(FormatConfig {
                    default: "tree".to_string(),
                    time_style: "iso".to_string(),
                    depth: 3,
                    tree_max_entries: 300,
                }),
                icons: Some(IconsConfig {
                    theme: "nerd".to_string(),
                }),
                colors: Some(ColorsConfig {
                    dir: Some("#8be9fd".to_string()),
                    exec: Some("#50fa7b".to_string()),
                    symlink: Some("#ff79c6".to_string()),
                    file: Some("#f8f8f2".to_string()),
                    git_modified: Some("#f1fa8c".to_string()),
                    git_added: Some("#50fa7b".to_string()),
                    git_deleted: Some("#ff5555".to_string()),
                    git_untracked: Some("#ffb86c".to_string()),
                    git_ignored: Some("#6272a4".to_string()),
                    git_renamed: Some("#8be9fd".to_string()),
                    git_conflicted: Some("#ff5555".to_string()),
                    perms: Some("#6272a4".to_string()),
                    size: Some("#50fa7b".to_string()),
                    date: Some("#8be9fd".to_string()),
                }),
                git: Some(GitConfig {
                    show_ignored: true,
                    show_untracked: true,
                }),
            },
        );

        // Nord
        themes.insert(
            "nord".to_string(),
            Theme {
                name: "nord".to_string(),
                display: Some(DisplayConfig {
                    icons: "always".to_string(),
                    color: "always".to_string(),
                    human_readable: true,
                    show_git: true,
                    group_dirs_first: true,
                }),
                format: Some(FormatConfig {
                    default: "tree".to_string(),
                    time_style: "iso".to_string(),
                    depth: 3,
                    tree_max_entries: 300,
                }),
                icons: Some(IconsConfig {
                    theme: "nerd".to_string(),
                }),
                colors: Some(ColorsConfig {
                    dir: Some("#81a1c1".to_string()),
                    exec: Some("#a3be8c".to_string()),
                    symlink: Some("#8fbcbb".to_string()),
                    file: Some("#d8dee9".to_string()),
                    git_modified: Some("#ebcb8b".to_string()),
                    git_added: Some("#a3be8c".to_string()),
                    git_deleted: Some("#bf616a".to_string()),
                    git_untracked: Some("#d08770".to_string()),
                    git_ignored: Some("#4c566a".to_string()),
                    git_renamed: Some("#81a1c1".to_string()),
                    git_conflicted: Some("#bf616a".to_string()),
                    perms: Some("#4c566a".to_string()),
                    size: Some("#a3be8c".to_string()),
                    date: Some("#81a1c1".to_string()),
                }),
                git: Some(GitConfig {
                    show_ignored: true,
                    show_untracked: true,
                }),
            },
        );

        // Solarized Dark
        themes.insert(
            "solarized-dark".to_string(),
            Theme {
                name: "solarized-dark".to_string(),
                display: Some(DisplayConfig {
                    icons: "always".to_string(),
                    color: "always".to_string(),
                    human_readable: true,
                    show_git: true,
                    group_dirs_first: true,
                }),
                format: Some(FormatConfig {
                    default: "tree".to_string(),
                    time_style: "iso".to_string(),
                    depth: 3,
                    tree_max_entries: 300,
                }),
                icons: Some(IconsConfig {
                    theme: "nerd".to_string(),
                }),
                colors: Some(ColorsConfig {
                    dir: Some("#268bd2".to_string()),
                    exec: Some("#859900".to_string()),
                    symlink: Some("#6c71c4".to_string()),
                    file: Some("#839496".to_string()),
                    git_modified: Some("#b58900".to_string()),
                    git_added: Some("#859900".to_string()),
                    git_deleted: Some("#dc322f".to_string()),
                    git_untracked: Some("#cb4b16".to_string()),
                    git_ignored: Some("#586e75".to_string()),
                    git_renamed: Some("#268bd2".to_string()),
                    git_conflicted: Some("#dc322f".to_string()),
                    perms: Some("#586e75".to_string()),
                    size: Some("#859900".to_string()),
                    date: Some("#268bd2".to_string()),
                }),
                git: Some(GitConfig {
                    show_ignored: true,
                    show_untracked: true,
                }),
            },
        );

        // Kanagawa Wave
        themes.insert(
            "kanagawa".to_string(),
            Theme {
                name: "kanagawa".to_string(),
                display: Some(DisplayConfig {
                    icons: "always".to_string(),
                    color: "always".to_string(),
                    human_readable: true,
                    show_git: true,
                    group_dirs_first: true,
                }),
                format: Some(FormatConfig {
                    default: "tree".to_string(),
                    time_style: "iso".to_string(),
                    depth: 3,
                    tree_max_entries: 300,
                }),
                icons: Some(IconsConfig {
                    theme: "nerd".to_string(),
                }),
                colors: Some(ColorsConfig {
                    dir: Some("#7e9cd8".to_string()),
                    exec: Some("#98bb6c".to_string()),
                    symlink: Some("#d27e99".to_string()),
                    file: Some("#dcd7ba".to_string()),
                    git_modified: Some("#c0a36e".to_string()),
                    git_added: Some("#98bb6c".to_string()),
                    git_deleted: Some("#e46876".to_string()),
                    git_untracked: Some("#ff9e3b".to_string()),
                    git_ignored: Some("#727169".to_string()),
                    git_renamed: Some("#7e9cd8".to_string()),
                    git_conflicted: Some("#ff5d62".to_string()),
                    perms: Some("#727169".to_string()),
                    size: Some("#98bb6c".to_string()),
                    date: Some("#7e9cd8".to_string()),
                }),
                git: Some(GitConfig {
                    show_ignored: true,
                    show_untracked: true,
                }),
            },
        );

        // Catppuccin Latte (light)
        themes.insert(
            "catppuccin-latte".to_string(),
            Theme {
                name: "catppuccin-latte".to_string(),
                display: Some(DisplayConfig {
                    icons: "always".to_string(),
                    color: "always".to_string(),
                    human_readable: true,
                    show_git: true,
                    group_dirs_first: true,
                }),
                format: Some(FormatConfig {
                    default: "tree".to_string(),
                    time_style: "iso".to_string(),
                    depth: 3,
                    tree_max_entries: 300,
                }),
                icons: Some(IconsConfig {
                    theme: "nerd".to_string(),
                }),
                colors: Some(ColorsConfig {
                    dir: Some("#1e66f5".to_string()),
                    exec: Some("#40a02b".to_string()),
                    symlink: Some("#8839ef".to_string()),
                    file: Some("#4c4f69".to_string()),
                    git_modified: Some("#df8e1d".to_string()),
                    git_added: Some("#40a02b".to_string()),
                    git_deleted: Some("#d20f39".to_string()),
                    git_untracked: Some("#fe640b".to_string()),
                    git_ignored: Some("#9ca0b0".to_string()),
                    git_renamed: Some("#1e66f5".to_string()),
                    git_conflicted: Some("#d20f39".to_string()),
                    perms: Some("#9ca0b0".to_string()),
                    size: Some("#40a02b".to_string()),
                    date: Some("#1e66f5".to_string()),
                }),
                git: Some(GitConfig {
                    show_ignored: true,
                    show_untracked: true,
                }),
            },
        );

        themes
    }

    /// Apply a theme to this config (overrides existing values)
    pub fn apply_theme(&mut self, theme: &Theme) {
        if let Some(display) = &theme.display {
            self.display = display.clone();
        }
        if let Some(format) = &theme.format {
            self.format = format.clone();
        }
        if let Some(icons) = &theme.icons {
            self.icons = icons.clone();
        }
        if let Some(colors) = &theme.colors {
            self.colors = colors.clone();
        }
        if let Some(git) = &theme.git {
            self.git = git.clone();
        }
    }
}

/// Effective configuration after merging base + overrides
#[derive(Debug, Clone)]
#[allow(dead_code)] // icons/colors/git are exposed for upcoming features
pub struct EffectiveConfig {
    pub display: DisplayConfig,
    pub format: FormatConfig,
    pub icons: IconsConfig,
    pub colors: ColorsConfig,
    pub git: GitConfig,
}

impl EffectiveConfig {
    fn from_base(base: &LsrConfig) -> Self {
        Self {
            display: base.display.clone(),
            format: base.format.clone(),
            icons: base.icons.clone(),
            colors: base.colors.clone(),
            git: base.git.clone(),
        }
    }

    fn apply_override(&mut self, override_config: &PerDirectoryConfig) {
        if let Some(v) = override_config.format.clone() {
            self.format.default = v;
        }
        if let Some(v) = override_config.depth {
            self.format.depth = v;
        }
        if let Some(v) = override_config.icons.clone() {
            self.display.icons = v;
        }
        if let Some(v) = override_config.color.clone() {
            self.display.color = v;
        }
        if let Some(v) = override_config.human_readable {
            self.display.human_readable = v;
        }
        if let Some(v) = override_config.show_git {
            self.display.show_git = v;
        }
    }
}

fn default_auto() -> String {
    "auto".to_string()
}
fn default_true() -> bool {
    true
}
fn default_false() -> bool {
    false
}
fn default_format() -> String {
    "default".to_string()
}
fn default_time_style() -> String {
    "locale".to_string()
}
fn default_depth() -> usize {
    usize::MAX
}
fn default_tree_max_entries() -> usize {
    100
}
fn default_source() -> String {
    "field".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_tree_depth_is_unlimited() {
        assert_eq!(FormatConfig::default().depth, usize::MAX);
        assert_eq!(default_depth(), usize::MAX);
    }

    /// Every theme must look different from every other one — a duplicate
    /// palette made `--theme dev` silently do nothing (regression test for
    /// the dev/default/tokyo-night copy-paste bug).
    #[test]
    fn builtin_theme_palettes_are_unique() {
        let themes = LsrConfig::builtin_themes();
        let mut seen: Vec<(String, String)> = Vec::new();
        for (name, theme) in &themes {
            let Some(colors) = &theme.colors else {
                continue; // minimal has no palette by design
            };
            let sig = format!("{colors:?}");
            for (other_name, other_sig) in &seen {
                assert_ne!(
                    sig, *other_sig,
                    "themes '{name}' and '{other_name}' have identical palettes"
                );
            }
            seen.push((name.clone(), sig));
        }
        assert!(seen.len() >= 10, "expected at least 10 palettes");
    }

    #[test]
    fn dev_theme_is_gone() {
        assert!(!LsrConfig::builtin_themes().contains_key("dev"));
    }

    /// `theme = "gruvbox"` in the config file must apply, without a CLI flag.
    #[test]
    fn theme_from_config_file_applies() {
        let dir = std::env::temp_dir().join(format!("lsr-theme-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        std::fs::write(&path, "theme = \"gruvbox\"\n").unwrap();

        let config = LsrConfig::load(None, Some(&path)).unwrap();
        let gruvbox = LsrConfig::builtin_themes()["gruvbox"].clone();
        assert_eq!(config.colors.dir, gruvbox.colors.as_ref().unwrap().dir);
        assert_eq!(config.display.color, "always");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A typo'd theme in the config file must be an error, not a no-op.
    #[test]
    fn unknown_theme_in_config_file_is_an_error() {
        let dir = std::env::temp_dir().join(format!("lsr-theme-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        std::fs::write(&path, "theme = \"nosuchtheme\"\n").unwrap();

        let err = LsrConfig::load(None, Some(&path)).unwrap_err();
        assert!(err.to_string().contains("unknown theme 'nosuchtheme'"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The CLI `--theme` flag wins over `theme =` in the config file.
    #[test]
    fn cli_theme_beats_config_theme() {
        let dir = std::env::temp_dir().join(format!("lsr-theme-cli-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        std::fs::write(&path, "theme = \"gruvbox\"\n").unwrap();

        let config = LsrConfig::load(Some("minimal"), Some(&path)).unwrap();
        assert_eq!(config.display.color, "never");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
