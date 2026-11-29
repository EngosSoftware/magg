use std::fmt::{Debug, Display, Formatter};

/// GitHub project.
#[derive(Debug, Default, Clone)]
pub struct GHProject {
    /// Project number.
    pub number: usize,
    /// Project title.
    pub title: String,
    /// Closed flag.
    pub closed: bool,
}

/// GitHub project item.
#[derive(Debug, Default, Clone)]
pub struct GHProjectItem {
    /// Item number.
    pub number: usize,
    /// Item title.
    #[allow(unused)]
    pub title: String,
    /// Item URL.
    pub url: String,
    /// Repository.
    pub repository: String,
    /// Status.
    pub status: String,
    /// Labels.
    pub labels: Vec<GHLabel>,
    /// Group label.
    pub group: Option<GHLabel>,
}

/// GitHub label.
#[derive(Clone, PartialEq, Eq)]
pub enum GHLabel {
    /// Releases.
    Rel,
    /// New features.
    Fea,
    /// Improvements and refactoring.
    Imp,
    /// Bug fixes.
    Fix,
    /// Dependency upgrades.
    Dep,
    /// Documentation and website updates.
    Doc,
    /// Research.
    Res,
    /// Security updates.
    Sec,
    /// Custom label.
    Custom(String),
}

impl From<&str> for GHLabel {
    fn from(value: &str) -> Self {
        match value {
            "g:rel" => Self::Rel,
            "g:fea" => Self::Fea,
            "g:imp" => Self::Imp,
            "g:fix" => Self::Fix,
            "g:dep" => Self::Dep,
            "g:doc" => Self::Doc,
            "g:res" => Self::Res,
            "g:sec" => Self::Sec,
            other => Self::Custom(other.to_string()),
        }
    }
}

impl Display for GHLabel {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Rel => "g:rel - Releases",
                Self::Fea => "g:fea - New features",
                Self::Imp => "g:imp - Improvements and refactoring",
                Self::Fix => "g:fix - Bug fixes",
                Self::Dep => "g:dep - Dependency upgrades",
                Self::Doc => "g:doc - Documentation and website updates",
                Self::Res => "g:res - Research",
                Self::Sec => "g:sec - Security updates",
                Self::Custom(other) => other,
            }
        )
    }
}

impl Debug for GHLabel {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

impl GHLabel {
    pub const fn is_group(&self) -> bool {
        matches!(
            self,
            Self::Rel
                | Self::Fea
                | Self::Imp
                | Self::Fix
                | Self::Dep
                | Self::Doc
                | Self::Res
                | Self::Sec
        )
    }

    pub fn groups() -> Vec<Self> {
        vec![
            Self::Rel,
            Self::Fea,
            Self::Imp,
            Self::Fix,
            Self::Dep,
            Self::Doc,
            Self::Res,
            Self::Sec,
        ]
    }
}
