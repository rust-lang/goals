use regex::Regex;
use std::sync::LazyLock;

pub static TEAM_ASKS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(TEAM ASKS\)\)\)").unwrap());

pub static CHAMPIONS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(CHAMPIONS\)\)\)").unwrap());

// List of not accepted goals
pub static GOALS_NOT_ACCEPTED_LIST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(GOALS NOT ACCEPTED\)\)\)").unwrap());

// List of large goals (goals with at least one Large team ask)
pub static LARGE_GOALS_LIST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(LARGE GOALS\)\)\)").unwrap());

// List of medium goals (goals with at least one Medium ask, no Large asks)
pub static MEDIUM_GOALS_LIST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(MEDIUM GOALS\)\)\)").unwrap());

// List of small goals (goals with only Small asks)
pub static SMALL_GOALS_LIST: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(SMALL GOALS\)\)\)").unwrap());

// Marker to create goal subchapters without rendering a table
pub static GOAL_CHAPTERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(GOAL CHAPTERS\)\)\)").unwrap());

// Highlight table (header + rows) filtered by theme
pub static HIGHLIGHT_TABLE_FILTERED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(HIGHLIGHT TABLE:\s*(.+?)\s*\)\)\)").unwrap());

// Highlight credits (people list) filtered by theme
pub static HIGHLIGHT_CREDITS_FILTERED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(HIGHLIGHT CREDITS:\s*(.+?)\s*\)\)\)").unwrap());

// Help requests from goals with a "Help wanted" section
pub static HELP_WANTED_TABLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(HELP WANTED TABLE\)\)\)").unwrap());

pub static GOALS_COUNT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(#GOALS\)\)\)").unwrap());

pub static VALID_TEAM_ASKS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(VALID TEAM ASKS\)\)\)").unwrap());

// List of all roadmap documents (the roadmap-*.md files themselves, not goals tagged with a roadmap)
pub static ROADMAPS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(ROADMAPS\)\)\)").unwrap());

// Marker to create roadmap subchapters without rendering a table
pub static ROADMAP_CHAPTERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(ROADMAP CHAPTERS\)\)\)").unwrap());

// Summary table of goals needing funding, filtered by roadmap theme
pub static FUNDING_TABLE_FILTERED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(FUNDING TABLE:\s*(.+?)\s*\)\)\)").unwrap());

// Summary table of goals needing funding, grouped by roadmap with header rows
pub static FUNDING_TABLE_GROUPED_BY_GOAL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(FUNDING TABLE GROUPED BY GOAL\)\)\)").unwrap());

// Summary table of goals needing funding, grouped by funding contact
pub static FUNDING_TABLE_GROUPED_BY_CONTACT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(FUNDING TABLE GROUPED BY CONTACT\)\)\)").unwrap());

// Funding legend showing emoji meanings
pub static FUNDING_LEGEND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\(\(\(FUNDING LEGEND\)\)\)").unwrap());

// Roadmap goal rows (no headers) filtered by roadmap name.
// Used inside manually authored markdown tables: `| (((ROADMAP ROWS: Theme))) |`
pub static ROADMAP_ROWS_FILTERED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\|\s*\(\(\(ROADMAP ROWS:\s*(.+?)\s*\)\)\)\s*\|").unwrap());

/// GitHub username.
///
/// According to [this random page I found with a google search](https://github.com/GrantBirki/github-username-regex-js):
/// * GitHub usernames may only contain alphanumeric characters or hyphens
/// * GitHub usernames cannot have multiple consecutive hyphens
/// * GitHub usernames cannot begin or end with a hyphen
/// * Usernames can have a maximum of 39 characters
pub static USERNAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"@([-_a-zA-Z0-9])+").unwrap());

pub static REPOSITORY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([^#/]*)/([^#/]*)").unwrap());

pub static TRACKING_ISSUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[([^#/]*)/([^#/]*)#([0-9]+)\]").unwrap());

pub static GITHUB_ISSUE_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"https://github.com/([^#/]*)/([^#/]*)/issues/([0-9]+)").unwrap());

pub static CHECKBOX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*[-*] \[[ x]\] ").unwrap());

pub static CHECKED_CHECKBOX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s*[-*] \[x\] ").unwrap());

pub static TRACKED_ISSUES_QUERY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\| *Tracked +issues *\| *\[(?P<repo>[^ ]*) (?P<query>[^]]*)\]\(.*\) *\| *$")
        .unwrap()
});

pub static SEE_ALSO_QUERY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\| *See also *\|(?P<issues>[^|]+)\| *$").unwrap());

pub static SEE_ALSO_ISSUE1: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?P<org>[^#/]*)/(?P<repo>[^#/]*)#(?P<issue>[0-9]+)").unwrap());

pub static SEE_ALSO_ISSUE2: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"https://github.com/(?P<org>[^#/]*)/(?P<repo>[^#/]*)/issues/(?P<issue>[0-9]+)")
        .unwrap()
});

/// True if the entire string `s` matches `re`
pub fn is_just(re: &Regex, s: &str) -> bool {
    let output = re.replace(s, "X");
    output == "X"
}

/// Metadata table rows like `[lang] champion` indicate the champion for the lang team
pub static CHAMPION_METADATA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\[(?P<team>.*)\] champion\s*$").unwrap());

/// Matches a markdown link like `[link text](url)` and captures the link text.
pub static MARKDOWN_LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[(?P<text>[^\]]+)\]\([^)]+\)$").unwrap());

/// If `s` is a markdown link like `[text](url)`, return the link text.
/// Otherwise return the original string (trimmed).
pub fn strip_markdown_link(s: &str) -> &str {
    let trimmed = s.trim();
    if let Some(caps) = MARKDOWN_LINK.captures(trimmed) {
        caps.name("text").unwrap().as_str()
    } else {
        trimmed
    }
}

pub static IDENTIFIERS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[-.A-Za-z]+").unwrap());
