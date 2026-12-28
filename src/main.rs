mod activity;
mod art;
mod directory;
mod followers;
mod guide;
mod world;
use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use world::{Id, LOCI, World, describe, token};

#[derive(Parser)]
#[command(version, about = "On the Pond · If evolution was a VCS")]
struct Args {
    #[arg(long, global = true, default_value = "lake")]
    dir: PathBuf,
    #[command(subcommand)]
    action: Action,
}
#[derive(Subcommand)]
enum Action {
    /// Create or advance a synthetic world to an absolute day
    Demo {
        #[arg(long, default_value_t = 65)]
        until: u32,
        /// Introduce one synthetic visitor on the final day of an experiment
        #[arg(long)]
        introduce: Option<u64>,
        /// Add an event to the final day. Repeat to combine effects.
        #[arg(long, value_enum)]
        event: Vec<activity::Kind>,
    },
    /// Record public followers and GitHub activity once per UTC date
    Census {
        #[arg(long)]
        github: String,
        #[arg(long)]
        date: u32,
        #[arg(long)]
        init: bool,
        /// Additional public repositories, e.g. an organization project
        #[arg(long, value_delimiter = ',')]
        repo: Vec<String>,
    },
    /// Read public follower pages from stdin and print a directory or updated profile
    Directory {
        #[arg(long)]
        account: String,
        #[arg(long)]
        profile: Option<PathBuf>,
    },
    /// Validate the ledger and regenerate the scene
    Render,
    /// Replay all days and compare the generated files
    Check,
    /// Show ancestry, newest first. Defaults to the most recent egg
    Log { specimen: Option<Id> },
    /// Inspect one genome
    Show { specimen: Id },
    /// Trace each allele to the specimen that introduced it
    Blame { specimen: Id },
    /// Compare the alleles of two specimens
    Diff { left: Id, right: Id },
    /// Find the original egg for a public numeric GitHub ID
    Find { account_id: u64 },
}
fn read(dir: &Path) -> Result<(World, String, u32)> {
    let stamp = fs::read_to_string(dir.join("source"))?;
    let (source, date) = stamp
        .trim()
        .split_once(' ')
        .context("invalid census stamp")?;
    ensure!(
        source
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'-'),
        "invalid source"
    );
    let data = fs::read_to_string(dir.join("history.jsonl"))?;
    ensure!(
        !source.is_empty() && (date != "0" || source == "demo"),
        "invalid census source"
    );
    Ok((World::replay(&data)?, source.to_string(), date.parse()?))
}
fn save(dir: &Path, w: &World, source: &str, date: u32, check: bool) -> Result<()> {
    let files = [
        ("history.jsonl", w.history().into_bytes()),
        ("pond.gif", art::gif(w)?),
        ("README.md", guide::guide(w, source, date == 0).into_bytes()),
        ("source", format!("{source} {date}\n").into_bytes()),
    ];
    if !check {
        fs::create_dir_all(dir)?;
    }
    let mut pending = vec![];
    for (file, bytes) in files {
        let path = dir.join(file);
        ensure!(!path.is_symlink(), "symlink refused");
        if path.exists() {
            ensure!(path.is_file(), "expected a file");
            if fs::read(&path)? == bytes {
                continue;
            }
        }
        ensure!(!check, "generated file {file} differs");
        let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
        tmp.write_all(&bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            tmp.as_file()
                .set_permissions(fs::Permissions::from_mode(0o644))?;
        }
        tmp.as_file().sync_all()?;
        pending.push((tmp, path));
    }
    for (tmp, path) in pending {
        tmp.persist(path)?;
    }
    println!(
        "Day {} · {} living · {} recorded · {}",
        w.day(),
        w.living.len(),
        w.ducks.len(),
        dir.display()
    );
    Ok(())
}
fn demo(w: &mut World, until: u32, introduce: Option<u64>, extra: &[activity::Kind]) {
    for day in w.day() + 1..=until {
        let mut keys = w.followers.clone();
        if day == 1 {
            keys.extend((1..=9).map(|id| token("demo", id)));
        }
        if day % 5 == 0 {
            keys.insert(token("demo", (9 + day / 5).into()));
        }
        if day == until
            && let Some(id) = introduce
        {
            keys.insert(token("demo", id));
        }
        w.tick(
            &keys,
            Some(activity::Activity::synthetic(
                day,
                if day == until { extra } else { &[] },
            )),
        );
    }
}
fn main() -> Result<()> {
    let Args { dir, action } = Args::parse();
    ensure!(!dir.is_symlink(), "symlink refused");
    match action {
        Action::Demo {
            until,
            introduce,
            event,
        } => {
            let mut w = if dir.exists() {
                let (w, user, date) = read(&dir)?;
                ensure!(user == "demo" && date == 0, "live world refused");
                w
            } else {
                World::default()
            };
            ensure!(
                until >= w.day().max(1) && until <= 3650,
                "choose an absolute day between the current day and 3650"
            );
            ensure!(
                (introduce.is_none() && event.is_empty()) || until > w.day(),
                "introductions and events need a new day"
            );
            demo(&mut w, until, introduce, &event);
            save(&dir, &w, "demo", 0, false)
        }
        Action::Census {
            github,
            date,
            init,
            repo,
        } => {
            let github = github.to_ascii_lowercase();
            activity::parse_date(date)?;
            let (mut w, last) = if init {
                ensure!(!dir.exists(), "init requires a new directory");
                (World::default(), 0)
            } else {
                let (w, user, last) = read(&dir)?;
                ensure!(last > 0 && github == user, "source mismatch");
                ensure!(date >= last, "out of order census");
                if date == last {
                    return save(&dir, &w, &user, last, true);
                }
                (w, last)
            };
            let (keys, activity) = followers::github(&github, &repo, date, last, &w)?;
            w.tick(&keys, Some(activity));
            save(&dir, &w, &github, date, false)
        }
        other => {
            let (w, source, date) = read(&dir)?;
            let duck = |id: usize| w.ducks.get(id).context("unknown specimen");
            match other {
                Action::Render | Action::Check => {
                    return save(&dir, &w, &source, date, matches!(other, Action::Check));
                }
                Action::Directory { account, profile } => {
                    ensure!(
                        date > 0 && source == account.to_ascii_lowercase(),
                        "expected a live census for the requested account"
                    );
                    let fragment = directory::render(&w, &source, std::io::stdin().lock())?;
                    if let Some(path) = profile {
                        ensure!(
                            path.is_file() && !path.is_symlink(),
                            "expected regular profile README"
                        );
                        print!(
                            "{}",
                            directory::insert(&fs::read_to_string(path)?, &fragment)?
                        );
                    } else {
                        print!("{fragment}");
                    }
                }
                Action::Log { specimen } => {
                    let id = specimen.unwrap_or(w.ducks.len() - 1);
                    duck(id)?;
                    for i in w.ancestors(id).iter().rev() {
                        println!("{}", describe(&w.ducks[*i]))
                    }
                }
                Action::Show { specimen } => {
                    let d = duck(specimen)?;
                    println!(
                        "{}\n{} · {} · generation {}",
                        describe(d),
                        d.stage(w.day()),
                        d.site(d.died.unwrap_or(w.day())),
                        d.generation
                    );
                    for (name, gene) in LOCI.iter().zip(d.birth.genes) {
                        println!("{name:12} {gene:02x}")
                    }
                }
                Action::Blame { specimen } => {
                    let d = duck(specimen)?;
                    for (k, name) in LOCI.iter().enumerate() {
                        let origin = &w.ducks[w.blame(specimen, k)];
                        println!(
                            "{}  {name:12} {:02x}  {}",
                            &origin.birth.revision[..8],
                            d.birth.genes[k],
                            origin.label()
                        );
                    }
                }
                Action::Diff { left, right } => {
                    let a = duck(left)?;
                    let b = duck(right)?;
                    for (i, name) in LOCI.iter().enumerate() {
                        let (x, y) = (a.birth.genes[i], b.birth.genes[i]);
                        if x != y {
                            println!("{name:12} {x:02x} -> {y:02x}")
                        }
                    }
                }
                Action::Find { account_id } => {
                    let id = w
                        .founders
                        .get(&token(&source, account_id))
                        .context("no recorded egg for this account")?;
                    println!("{}", describe(duck(*id)?))
                }
                _ => unreachable!(),
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests;
