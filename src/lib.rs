pub mod config;
pub mod format_champions;
pub mod format_team_support;
pub mod gh;
pub mod goal;
pub mod markdown_processor;
pub mod markwaydown;
pub mod re;
pub mod team;
pub mod util;
pub use spanned;
pub mod title;

#[cfg(feature = "book")]
pub mod goal_preprocessor;

#[cfg(feature = "cli")]
pub mod issues;
#[cfg(feature = "cli")]
pub mod team_repo;
