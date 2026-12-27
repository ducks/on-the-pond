// Only a digest and a closed category cross the API / history boundary.
use crate::world::{World, hash};
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, Days, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Ord, PartialOrd, clap::ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Push,
    Create,
    Delete,
    Fork,
    Star,
    Issue,
    Comment,
    Discussion,
    Pull,
    Merge,
    Review,
    Release,
    Wiki,
    Member,
    Public,
    Other,
}
use Kind::*;
impl Kind {
    fn from_event(name: &str, payload: &serde_json::Value) -> Self {
        match name {
            "PushEvent" => Push,
            "CreateEvent" => Create,
            "DeleteEvent" => Delete,
            "WatchEvent" => Star,
            "ForkEvent" => Fork,
            "IssuesEvent" => Issue,
            "CommitCommentEvent" | "IssueCommentEvent" => Comment,
            "DiscussionEvent" | "DiscussionCommentEvent" => Discussion,
            "PullRequestEvent"
                if payload["action"] == "merged"
                    || payload["action"] == "closed"
                        && (payload["pull_request"]["merged"] == true
                            || payload["pull_request"]["merged_at"].is_string()) =>
            {
                Merge
            }
            "PullRequestEvent" => Pull,
            "PullRequestReviewEvent" | "PullRequestReviewCommentEvent" => Review,
            "ReleaseEvent" => Release,
            "GollumEvent" => Wiki,
            "MemberEvent" => Member,
            "PublicEvent" => Public,
            _ => Other,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Push => "Pushes",
            Create => "New refs and repositories",
            Delete => "Deleted refs",
            Fork => "Forks",
            Star => "Stars",
            Issue => "Issue activity",
            Comment => "Comments",
            Discussion => "Discussions",
            Pull => "Pull requests",
            Merge => "Merged PRs",
            Review => "Reviews",
            Release => "Releases",
            Wiki => "Wiki edits",
            Member => "Membership",
            Public => "Newly public projects",
            Other => "Other events",
        }
    }
    pub fn effect(self) -> &'static str {
        match self {
            Push | Delete | Other => "Ripples",
            Star | Public => "Fireflies",
            Create | Wiki | Member => "Water lilies",
            Issue | Comment | Discussion => "Rain",
            Pull | Review => "Nesting cover",
            Fork => "Cross-habitat pairing",
            Release | Merge => "Shooting star and extra nest",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    pub events: BTreeMap<String, Kind>,
    pub repositories: usize,
    pub limited_feeds: usize,
    pub gap: bool,
}
impl Activity {
    pub fn counts(&self) -> BTreeMap<Kind, usize> {
        let mut counts = BTreeMap::new();
        for &kind in self.events.values() {
            *counts.entry(kind).or_default() += 1;
        }
        counts
    }
    pub fn count(&self, kinds: &[Kind]) -> usize {
        self.events.values().filter(|k| kinds.contains(k)).count()
    }
    pub fn cover(&self) -> usize {
        self.count(&[Pull, Review, Create, Wiki, Member]).min(8)
    }
    pub fn bonus(&self) -> usize {
        usize::from(self.count(&[Release, Merge]) > 0)
    }
    pub fn seed(&self) -> u64 {
        if self.events.is_empty() {
            return 0;
        }
        let encoded = serde_json::to_string(&self.events).unwrap();
        u64::from_str_radix(&hash(&encoded)[..16], 16).unwrap()
    }
    pub fn synthetic(day: u32, extra: &[Kind]) -> Self {
        let choices = [
            Push, Create, Delete, Fork, Star, Issue, Comment, Discussion, Pull, Merge, Review,
            Release, Wiki, Member, Public, Other,
        ];
        let mut a = Self {
            repositories: 4,
            ..Default::default()
        };
        let sample = if day.is_multiple_of(13) {
            vec![
                Star, Star, Push, Push, Discussion, Create, Review, Merge, Fork,
            ]
        } else {
            vec![choices[day as usize % choices.len()], Push]
        };
        for (i, &kind) in sample.iter().chain(extra).enumerate() {
            a.events.insert(digest(&format!("demo/{day}/{i}")), kind);
        }
        a
    }
}
fn digest(id: &str) -> String {
    hash(&format!("github/event/{id}"))[..24].into()
}
pub fn parse_date(date: u32) -> Result<NaiveDate> {
    ensure!(
        (20000101..=29991231).contains(&date),
        "expected UTC YYYYMMDD"
    );
    NaiveDate::parse_from_str(&date.to_string(), "%Y%m%d").context("expected a valid UTC date")
}
#[derive(Deserialize)]
struct Repo {
    full_name: String,
    private: bool,
    visibility: String,
}
#[derive(Deserialize)]
struct Actor {
    login: String,
}
#[derive(Deserialize)]
struct Event {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    public: bool,
    created_at: DateTime<Utc>,
    actor: Actor,
    #[serde(default)]
    payload: serde_json::Value,
}
fn repo_name(name: &str) -> bool {
    let Some((owner, repo)) = name.split_once('/') else {
        return false;
    };
    !owner.is_empty()
        && owner
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        && !matches!(repo, "" | "." | "..")
        && repo
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
}

pub fn collect(
    user: &str,
    extra: &[String],
    date: u32,
    last: u32,
    w: &World,
    mut get: impl FnMut(&str) -> Result<Vec<u8>>,
) -> Result<Activity> {
    let today = parse_date(date)?;
    let previous = if last == 0 { today } else { parse_date(last)? };
    let since = previous - Days::new(2);
    let mut repos = BTreeSet::new();
    for page in 1..=10 {
        let rows: Vec<Repo> = serde_json::from_slice(&get(&format!(
            "users/{user}/repos?type=owner&sort=full_name&direction=asc&per_page=100&page={page}"
        ))?)
        .context("invalid repository list")?;
        ensure!(rows.len() <= 100, "oversized repository page");
        for r in &rows {
            if r.private || r.visibility != "public" {
                continue;
            }
            let name = r.full_name.to_ascii_lowercase();
            ensure!(
                repo_name(&name) && name.starts_with(&format!("{user}/")) && repos.insert(name),
                "invalid or duplicate repository"
            );
        }
        if rows.len() < 100 {
            break;
        }
        ensure!(page < 10, "repository scan exceeded ten pages");
    }
    for name in extra {
        ensure!(repo_name(name), "invalid extra repository");
        let name = name.to_ascii_lowercase();
        if !repos.contains(&name) {
            let r: Repo = serde_json::from_slice(&get(&format!("repos/{name}"))?)?;
            ensure!(
                !r.private && r.visibility == "public" && r.full_name.eq_ignore_ascii_case(&name),
                "expected matching public repository"
            );
            repos.insert(name);
        }
    }
    let mut activity = Activity {
        repositories: repos.len(),
        gap: (today - previous).num_days() > 30,
        ..Default::default()
    };
    let paths = std::iter::once(format!("users/{user}/events/public"))
        .chain(repos.iter().map(|r| format!("repos/{r}/events")));
    for path in paths {
        for page in 1..=3 {
            let rows: Vec<Event> =
                serde_json::from_slice(&get(&format!("{path}?per_page=100&page={page}"))?)
                    .context("invalid public event feed")?;
            ensure!(rows.len() <= 100, "oversized event page");
            let mut oldest = today;
            for e in &rows {
                let day = e.created_at.date_naive();
                oldest = oldest.min(day);
                if !e.public
                    || day < since
                    || day > today
                    || e.actor.login.eq_ignore_ascii_case("github-actions[bot]")
                {
                    continue;
                }
                ensure!(!e.id.is_empty() && !e.kind.is_empty(), "incomplete event");
                let key = digest(&e.id);
                if !w.seen.contains(&key) {
                    let kind = Kind::from_event(&e.kind, &e.payload);
                    if let Some(old) = activity.events.insert(key, kind) {
                        ensure!(old == kind, "inconsistent duplicate event");
                    }
                }
            }
            if rows.len() < 100 || oldest < since {
                break;
            }
            if page == 3 {
                activity.limited_feeds += 1;
            }
        }
    }
    if activity.limited_feeds > 0 || activity.gap {
        eprintln!(
            "warning: activity coverage may be incomplete ({} full feeds, long gap: {})",
            activity.limited_feeds, activity.gap
        )
    }
    Ok(activity)
}
