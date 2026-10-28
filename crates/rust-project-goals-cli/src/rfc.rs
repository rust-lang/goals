use std::{collections::BTreeSet, fmt::Display, path::Path, process::Command, time::Duration};

use rust_project_goals::{
    gh::{
        issue_id::{IssueId, Repository},
        issues::{
            change_milestone, change_title, create_comment, create_issue, fetch_issue,
            list_issues_in_milestone, lock_issue, sync_assignees, sync_labels, update_issue_body,
            CONTINUING_GOAL_PREFIX, LOCK_TEXT, ROADMAP_LABEL,
        },
        labels::GhLabel,
    },
    goal::{self, GoalDocument},
    spanned::{self, Error, Result, Spanned},
    team::{get_person_data, TeamName},
};

fn validate_path(path: &Path) -> Result<String> {
    if !path.is_dir() {
        spanned::bail_here!("RFC path should be a directory like src/2024h2");
    };

    if path.is_absolute() {
        spanned::bail_here!("RFC path should be relative");
    }

    let timeframe = path
        .components()
        .next_back()
        .unwrap()
        .as_os_str()
        .to_str()
        .ok_or_else(|| Error::str(format!("invalid path `{}`", path.display())))?;

    Ok(timeframe.to_string())
}

pub fn generate_issues(
    repository: &Repository,
    path: &Path,
    commit: bool,
    sleep: u64,
) -> Result<()> {
    // Verify the `gh` client is installed to compute which actions need to be taken in the repo.
    let sanity_check = Command::new("gh").arg("--version").output();
    if sanity_check.is_err() {
        spanned::bail_here!(
            "The github `gh` client is missing and needs to be installed and configured with a token."
        );
    }

    // Hacky but works: we loop because after creating the issue, we sometimes have additional sync to do,
    // and it's easier this way.
    let mut iteration_count = 0;
    const MAX_ITERATIONS: usize = 10;

    loop {
        iteration_count += 1;
        if iteration_count > MAX_ITERATIONS {
            spanned::bail_here!(
                "Fixed point iteration failed to converge after {} iterations. \
                 This may indicate duplicate tracking issues assigned to multiple goals.",
                MAX_ITERATIONS
            );
        }
        let timeframe = validate_path(path)?;

        let mut goal_documents = goal::goals_in_dir(path)?;
        goal_documents.retain(|gd| gd.is_not_not_accepted());

        let teams_with_asks = teams_with_asks(&goal_documents);
        let mut actions = initialize_labels(repository, &teams_with_asks)?;
        actions.extend(initialize_issues(repository, &timeframe, &goal_documents)?);

        if actions.is_empty() {
            return Ok(());
        }

        if commit {
            progress_bar::init_progress_bar(actions.len());
            progress_bar::set_progress_bar_action(
                "Executing",
                progress_bar::Color::Blue,
                progress_bar::Style::Bold,
            );
            let mut success = 0;
            for action in actions.into_iter() {
                progress_bar::print_progress_bar_info(
                    "Action",
                    &format!("{}", action),
                    progress_bar::Color::Green,
                    progress_bar::Style::Bold,
                );
                if let Err(e) = action.execute(repository, &timeframe) {
                    progress_bar::print_progress_bar_info(
                        "Error",
                        &format!("{}", e),
                        progress_bar::Color::Red,
                        progress_bar::Style::Bold,
                    );
                } else {
                    success += 1;
                }
                progress_bar::inc_progress_bar();

                std::thread::sleep(Duration::from_millis(sleep));
            }
            progress_bar::finalize_progress_bar();
            if success == 0 {
                spanned::bail_here!("all actions failed, aborting");
            }

            // Clear the cached issues since we just modified them
            if let Err(e) = rust_project_goals::gh::issues::clear_milestone_issues_cache(&timeframe)
            {
                eprintln!("Warning: Failed to clear issues cache: {}", e);
            }
        } else {
            eprintln!("Actions to be executed:");
            for action in &actions {
                eprintln!("* {action}");
            }
            eprintln!();
            eprintln!("Use `--commit` to execute the actions.");
            return Ok(());
        }

        eprintln!("Waiting for github commands to propagate.");
        std::thread::sleep(Duration::from_millis(1000));
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GithubIssue<'doc> {
    pub title: String,
    pub assignees: BTreeSet<String>,
    pub body: String,
    pub labels: Vec<String>,
    pub tracking_issue: Option<&'doc IssueId>,
    pub goal_document: &'doc GoalDocument,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum GithubAction<'doc> {
    CreateLabel {
        label: GhLabel,
    },

    CreateIssue {
        issue: GithubIssue<'doc>,
    },

    ChangeTitle {
        number: u64,
        title: String,
    },

    ChangeMilestone {
        number: u64,
        milestone: String,
    },

    Comment {
        number: u64,
        body: String,
    },

    UpdateIssueBody {
        number: u64,
        body: String,
    },

    // We intentionally do not sync the issue *text*, because it may have been edited.
    SyncAssignees {
        number: u64,
        remove_owners: BTreeSet<String>,
        add_owners: BTreeSet<String>,
    },

    SyncLabels {
        number: u64,
        remove_labels: BTreeSet<String>,
        add_labels: BTreeSet<String>,
    },

    LockIssue {
        number: u64,
    },
}

/// Initializes the required `T-<team>` labels on the repository.
/// Warns if the labels are found with wrong color.
fn initialize_labels(
    repository: &Repository,
    teams_with_asks: &BTreeSet<&TeamName>,
) -> Result<BTreeSet<GithubAction<'static>>> {
    const TEAM_LABEL_COLOR: &str = "bfd4f2";

    let mut desired_labels: BTreeSet<_> = teams_with_asks
        .iter()
        .map(|team| {
            let label_name = team.gh_label();

            GhLabel {
                name: label_name,
                color: TEAM_LABEL_COLOR.to_string(),
            }
        })
        .collect();

    desired_labels.insert(GhLabel {
        name: "C-tracking-issue".to_string(),
        color: "f5f1fd".to_string(),
    });

    desired_labels.insert(GhLabel {
        name: ROADMAP_LABEL.to_string(),
        color: "5319E7".to_string(),
    });

    for existing_label in GhLabel::list(repository)? {
        desired_labels.remove(&existing_label);
    }

    Ok(desired_labels
        .into_iter()
        .map(|label| GithubAction::CreateLabel { label })
        .collect())
}

/// Initializes the required `T-<team>` labels on the repository.
/// Warns if the labels are found with wrong color.
fn initialize_issues<'doc>(
    repository: &Repository,
    timeframe: &str,
    goals: &'doc [GoalDocument],
) -> Result<BTreeSet<GithubAction<'doc>>> {
    goal::validate_unique_tracking_issues(goals)?;

    // the set of issues we want to exist
    let desired_issues: BTreeSet<GithubIssue> = goals
        .iter()
        .map(|goal_document| issue(timeframe, goal_document))
        .collect::<Result<_>>()?;

    // the list of existing issues in the target milestone
    let milestone_issues = list_issues_in_milestone(repository, timeframe)?;

    let mut actions = BTreeSet::new();

    // Go through each of the issues we want to exist (derived from the goals defined in the target folder)
    for desired_issue in desired_issues {
        // Check if we already created a tracking issue...
        //
        let existing_issue = if let Some(tracking_issue) = desired_issue.tracking_issue {
            // a. We first check if there is a declared tracking issue in the markdown file.
            // If so, check if we've already loaded its data.
            if let Some(issue) = milestone_issues
                .iter()
                .find(|issue| issue.number == tracking_issue.number)
            {
                // If so, reuse it to avoid latency.
                Some(issue.clone())
            } else {
                // If not, load its information from the repository by number.
                let existing_issue =
                    fetch_issue(repository, tracking_issue.number).map_err(|e| {
                        e.wrap_str(Spanned::here(format!(
                            "error while fetching declared tracking issue {} for goal {}",
                            tracking_issue.number,
                            desired_issue.goal_document.path.display(),
                        )))
                    })?;
                Some(existing_issue)
            }
        } else {
            // b. If the markdown does not have a declared tracking issue, then we can search through
            // the issues in the milestone for one with the correct title.
            // We could also do a fresh GH query for an issue with the desired title
            // but that is slower.
            //
            // This addresses a kind of awkward gap in our handling-- when a new project goal
            // is created, we first create an issue for it, then do a loop and execute again.
            // This second time, we will find the issue with the known title, get its
            // number, and put that number into the markdown.
            milestone_issues
                .iter()
                .find(|issue| issue.title == desired_issue.title)
                .cloned()
        };

        match existing_issue {
            Some(existing_issue) => {
                if existing_issue.assignees != desired_issue.assignees {
                    actions.insert(GithubAction::SyncAssignees {
                        number: existing_issue.number,
                        remove_owners: existing_issue
                            .assignees
                            .difference(&desired_issue.assignees)
                            .cloned()
                            .collect(),
                        add_owners: desired_issue
                            .assignees
                            .difference(&existing_issue.assignees)
                            .cloned()
                            .collect(),
                    });
                }

                // Compare labels - convert existing issue labels to strings for comparison
                let existing_label_names: BTreeSet<String> = existing_issue
                    .labels
                    .iter()
                    .map(|label| label.name.clone())
                    .collect();
                let desired_label_names: BTreeSet<String> = desired_issue
                    .labels
                    .iter()
                    .cloned()
                    .chain(existing_issue.labels.iter().filter(|&label| matches!(
                            label.name.as_str(),
                            "ex-2025h2"
                                | "Flagship Goal"
                                | "R-every-4-weeks"
                                | "R-every-2-weeks"
                                | "R-every-week"
                                | "S-blocked-funding"
                                | "S-blocked-contributors"
                        )).map(|label| label.name.clone()))
                    .collect();

                if existing_label_names != desired_label_names {
                    actions.insert(GithubAction::SyncLabels {
                        number: existing_issue.number,
                        remove_labels: existing_label_names
                            .difference(&desired_label_names)
                            .cloned()
                            .collect(),
                        add_labels: desired_label_names
                            .difference(&existing_label_names)
                            .cloned()
                            .collect(),
                    });
                }

                if existing_issue.title != desired_issue.title {
                    actions.insert(GithubAction::ChangeTitle {
                        number: existing_issue.number,
                        title: desired_issue.title,
                    });
                }

                if existing_issue.milestone.as_ref().map(|m| m.title.as_str()) != Some(timeframe) {
                    actions.insert(GithubAction::ChangeMilestone {
                        number: existing_issue.number,
                        milestone: timeframe.to_string(),
                    });
                    actions.insert(GithubAction::Comment {
                        number: existing_issue.number,
                        body: format!("{CONTINUING_GOAL_PREFIX} {timeframe}",),
                    });
                }

                if !existing_issue.was_locked() {
                    actions.insert(GithubAction::LockIssue {
                        number: existing_issue.number,
                    });
                }

                if existing_issue.body != desired_issue.body {
                    actions.insert(GithubAction::UpdateIssueBody {
                        number: existing_issue.number,
                        body: desired_issue.body,
                    });
                }
            }

            None => {
                actions.insert(GithubAction::CreateIssue {
                    issue: desired_issue,
                });
            }
        }
    }

    Ok(actions)
}

fn issue<'doc>(timeframe: &str, document: &'doc GoalDocument) -> Result<GithubIssue<'doc>> {
    let mut assignees = BTreeSet::default();
    for username in document.metadata.owner_usernames() {
        if let Some(data) = get_person_data(username)? {
            assignees.insert(data.github_username.clone());
        }
    }

    let mut labels = vec!["C-tracking-issue".to_string()];
    if document.all_roadmaps().is_some() {
        labels.push("Roadmap Goal".to_string());
    }
    for team in document.teams_with_asks() {
        labels.push(team.gh_label());
    }

    Ok(GithubIssue {
        title: document.metadata.title.to_string(),
        assignees,
        body: issue_text(timeframe, document),
        labels,
        tracking_issue: document.metadata.tracking_issue.as_ref(),
        goal_document: document,
    })
}

fn goal_document_link(timeframe: &str, document: &GoalDocument) -> String {
    let goal_file = document.link_path.file_stem().unwrap().to_str().unwrap();
    format!("[{timeframe}/{goal_file}](https://goals.rust-lang.org/{timeframe}/{goal_file}.html)")
}

const MAX_ZULIP_TOPIC_LEN: usize = 60;
const ZULIP_GOALS_TOPIC_URL: &str =
    "https://rust-lang.zulipchat.com/#narrow/channel/435869-goals/topic/";

fn zulip_topic(goal_name: &str, issue_number: u64) -> String {
    let goal_number = format!("(goals#{issue_number})");
    let mut title = String::new();
    for word in goal_name.split_whitespace() {
        if title.len() + word.len() + 1 + goal_number.len() >= MAX_ZULIP_TOPIC_LEN {
            break;
        }
        title.push_str(word);
        title.push(' ');
    }
    title.push_str(&goal_number);
    assert!(title.len() < MAX_ZULIP_TOPIC_LEN);
    title
}

/// URL-encodes a Zulip topic and returns a full URL to it.
///
/// See <https://zulip.com/api/zulip-urls#operand-encoding-and-decoding>.
fn zulip_topic_url(topic: &str) -> String {
    let mut encoded = String::with_capacity(topic.len());
    for byte in topic.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            // Zulip uses percent-encoding with additional replacements:
            // - `%` -> `.`
            // - `.` -> `.2E`
            // - `(` -> `.28`
            // - `)` -> `.29`
            use std::fmt::Write as _;
            write!(&mut encoded, ".{byte:02X}").expect("String's Write doesn't Err");
        }
    }
    format!("{ZULIP_GOALS_TOPIC_URL}{encoded}")
}

#[cfg(test)]
mod zulip_tests {
    use super::{zulip_topic, zulip_topic_url, MAX_ZULIP_TOPIC_LEN};

    #[test]
    fn zulip_basic_topic() {
        assert_eq!(
            zulip_topic("Comprehensive niche checks", 262),
            "Comprehensive niche checks (goals#262)"
        );
    }

    #[test]
    fn zulip_long_topic_truncated() {
        let topic = zulip_topic(
            "one two three four five six seven eight nine ten eleven twelve thirteen",
            123,
        );

        assert_eq!(
            topic,
            "one two three four five six seven eight nine (goals#123)"
        );
        assert!(topic.len() < MAX_ZULIP_TOPIC_LEN);
    }

    #[test]
    fn zulip_url_encoding() {
        assert_eq!(
            zulip_topic_url("A topic (goals#42)"),
            "https://rust-lang.zulipchat.com/#narrow/channel/435869-goals/topic/A.20topic.20.28goals.2342.29"
        );
    }
}

fn issue_text(timeframe: &str, document: &GoalDocument) -> String {
    format!(
        r##"
| Metadata         | |
| --------         | --- |
| Contact          | {contact} |
| Team(s)          | {teams} |
| Goal document    | {goaldocument} |
{funding_contact_row}
## Summary

{summary}

---

{lock_text}
"##,
        contact = document.metadata.owner_usernames().join(", "),
        summary = document.summary,
        goaldocument = goal_document_link(timeframe, document),
        teams = document
            .teams_with_asks()
            .into_iter()
            .map(|team| {
                let link = team.name_and_link();
                match document.metadata.champions.get(team) {
                    Some(champion) if !champion.content.trim().is_empty() => {
                        format!("{link} ({})", champion.content.trim())
                    }
                    _ => link,
                }
            })
            .collect::<Vec<_>>()
            .join(", "),
        funding_contact_row = if document.needs_funding() {
            format!("| Funding contact  | {} |\n", document.funding_contact())
        } else {
            String::new()
        },
        lock_text = match &document.metadata.tracking_issue {
            Some(issue) => {
                let topic = zulip_topic(document.metadata.title.displayable(), issue.number);
                let topic_url = zulip_topic_url(&topic);
                format!(
                    "{LOCK_TEXT}\n\nFor general questions or comments, \
                    please contact a goal owner or post in the [Zulip topic]({topic_url})."
                )
            }
            None => LOCK_TEXT.to_string(),
        },
    )
}

fn teams_with_asks(goal_documents: &[GoalDocument]) -> BTreeSet<&'static TeamName> {
    goal_documents
        .iter()
        .flat_map(|g| g.team_involvement.teams())
        .collect()
}

impl Display for GithubAction<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GithubAction::CreateLabel {
                label: GhLabel { name, color },
            } => {
                write!(f, "create label `{}` with color `{}`", name, color)
            }
            GithubAction::CreateIssue { issue } => {
                write!(f, "create issue \"{}\"", issue.title,)
            }
            GithubAction::ChangeMilestone { number, milestone } => {
                write!(f, "update issue #{} milestone to \"{}\"", number, milestone)
            }
            GithubAction::ChangeTitle { number, title } => {
                write!(f, "update issue #{} title to \"{}\"", number, title)
            }
            GithubAction::Comment { number, body } => {
                write!(f, "post comment on issue #{}: \"{}\"", number, body)
            }
            GithubAction::UpdateIssueBody { number, body: _ } => {
                write!(f, "update the body on issue #{}", number)
            }
            GithubAction::SyncAssignees {
                number,
                remove_owners,
                add_owners,
            } => {
                write!(
                    f,
                    "sync issue #{} assignees ({})",
                    number,
                    remove_owners
                        .iter()
                        .map(|s| format!("-{}", s))
                        .chain(add_owners.iter().map(|s| format!("+{}", s)))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            GithubAction::SyncLabels {
                number,
                remove_labels,
                add_labels,
            } => {
                write!(
                    f,
                    "sync issue #{} labels ({})",
                    number,
                    remove_labels
                        .iter()
                        .map(|s| format!("-{}", s))
                        .chain(add_labels.iter().map(|s| format!("+{}", s)))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            GithubAction::LockIssue { number } => {
                write!(f, "lock issue #{}", number)
            }
        }
    }
}

impl GithubAction<'_> {
    pub fn execute(self, repository: &Repository, timeframe: &str) -> Result<()> {
        match self {
            GithubAction::CreateLabel { label } => {
                label.create(repository)?;
                Ok(())
            }

            GithubAction::CreateIssue {
                issue:
                    GithubIssue {
                        title,
                        assignees,
                        body,
                        labels,
                        tracking_issue: _,
                        goal_document,
                    },
            } => {
                let issue_id =
                    create_issue(repository, &body, &title, &labels, &assignees, timeframe)?;

                goal_document.link_issue(&issue_id)?;
                lock_issue(repository, issue_id.number)?;

                Ok(())
            }

            GithubAction::ChangeMilestone { number, milestone } => {
                change_milestone(repository, number, &milestone)?;
                Ok(())
            }

            GithubAction::ChangeTitle { number, title } => {
                change_title(repository, number, &title)?;
                Ok(())
            }

            GithubAction::Comment { number, body } => {
                create_comment(repository, number, &body)?;
                Ok(())
            }

            GithubAction::UpdateIssueBody { number, body } => {
                update_issue_body(repository, number, &body)?;
                Ok(())
            }

            GithubAction::SyncAssignees {
                number,
                remove_owners,
                add_owners,
            } => {
                // NOTE: Swallow errors here because sometimes people are not present in the org.
                // We don't want to stop everything for that.
                sync_assignees(repository, number, &remove_owners, &add_owners)?;
                Ok(())
            }

            GithubAction::SyncLabels {
                number,
                remove_labels,
                add_labels,
            } => {
                sync_labels(repository, number, &remove_labels, &add_labels)?;
                Ok(())
            }

            GithubAction::LockIssue { number } => lock_issue(repository, number),
        }
    }
}
