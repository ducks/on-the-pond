// Join public follower pages to an already committed census. Never advance the simulation here.
use crate::world::{LOCI, World, token};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    io::Read,
};

#[derive(Deserialize)]
struct Account {
    id: u64,
    login: String,
}

fn valid_name(name: &str) -> bool {
    (1..=39).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
}

pub fn render(w: &World, owner: &str, input: impl Read) -> Result<String> {
    ensure!(valid_name(owner), "invalid census owner");
    let pages: Vec<Vec<Account>> = serde_json::from_reader(input.take(12_000_001))
        .context("expected public follower pages from gh api --paginate --slurp")?;
    ensure!(
        !pages.is_empty() && pages.len() <= 50,
        "invalid follower page count"
    );
    let mut followers = BTreeMap::new();
    let mut ids = BTreeSet::new();
    for (i, page) in pages.iter().enumerate() {
        ensure!(
            page.len() <= 100 && (i + 1 == pages.len() || page.len() == 100),
            "incomplete follower pages"
        );
        for account in page {
            ensure!(
                account.id > 0 && valid_name(&account.login) && ids.insert(account.id),
                "invalid or duplicate follower"
            );
            let name = account.login.to_ascii_lowercase();
            ensure!(followers.insert(name, account).is_none(), "duplicate login");
        }
    }
    let mut entries = Vec::new();
    for account in followers.values() {
        let key = token(owner, account.id);
        // New followers wait until their egg exists. Departures drop out of the current view.
        if w.followers.contains(&key) {
            let &id = w
                .founders
                .get(&key)
                .context("missing founder for census follower")?;
            entries.push((account, &w.ducks[id]));
        }
    }
    ensure!(
        w.followers.is_empty() || !entries.is_empty(),
        "no live accounts matched the census, refusing empty directory"
    );
    let mut children = BTreeMap::<usize, Vec<usize>>::new();
    for duck in &w.ducks {
        for &parent in &duck.birth.parents {
            children.entry(parent).or_default().push(duck.birth.id);
        }
    }
    let mut md = String::new();
    let day = w.day();
    let n = entries.len();
    writeln!(
        md,
        "<details>\n<summary><strong>Find your duck</strong> · {n} {} · Day {day:03}</summary>\n",
        if n == 1 { "lineage" } else { "lineages" }
    )?;
    writeln!(
        md,
        "Follow **{owner}** to add an egg at the next daily census. Expand your name to see your duck’s genes and family tree.\n"
    )?;
    writeln!(
        md,
        "_This directory lists current followers. Your username and specimen number remain in public Git history if you unfollow._\n"
    )?;
    for (account, d) in entries {
        let name = &account.login;
        let id = d.birth.id;
        let stage = d.stage(day);
        writeln!(
            md,
            "<details>\n<summary><img src=\"https://avatars.githubusercontent.com/u/{}?s=48\" width=\"22\" height=\"22\" alt=\"\"> <strong>{name}</strong> · <code>#{id:03}</code> {} · {stage}</summary>\n",
            account.id,
            d.name()
        )?;
        let root = &w.ducks[d.birth.parents[0]];
        writeln!(
            md,
            "[GitHub profile](https://github.com/{name}) · {} · Introduced on day {} · {}\n",
            d.site(d.died.unwrap_or(day)),
            d.born,
            if let Some(end) = d.died {
                format!("Died on day {end}")
            } else {
                format!("Age {}d", day - d.born)
            }
        )?;
        writeln!(
            md,
            "**Ancestry** · `{}` → `{}` · Generation {}\n",
            root.label(),
            d.label(),
            d.generation
        )?;
        let genes = LOCI
            .iter()
            .zip(d.birth.genes)
            .map(|(name, value)| format!("{name} `{value:02x}`"))
            .collect::<Vec<_>>()
            .join(" · ");
        writeln!(md, "**Genome** · {genes}\n")?;
        if let Some(kids) = children.get(&id) {
            let latest = kids
                .iter()
                .rev()
                .take(5)
                .map(|&i| format!("`{}`", w.ducks[i].label()))
                .collect::<Vec<_>>()
                .join(" · ");
            writeln!(
                md,
                "**Offspring** · {} total · Latest first · {latest}\n",
                kids.len()
            )?;
        }
        writeln!(md, "</details>\n")?;
    }
    writeln!(md, "</details>")?;
    Ok(md)
}

// Produce a candidate file on stdout. The caller owns the write.
pub fn insert(original: &str, fragment: &str) -> Result<String> {
    const START: &str = "<!-- pond:directory:start -->";
    const END: &str = "<!-- pond:directory:end -->";
    ensure!(
        original.matches(START).count() == 1 && original.matches(END).count() == 1,
        "expected one directory marker pair"
    );
    let (before, tail) = original.split_once(START).unwrap();
    let (old, after) = tail.split_once(END).context("reversed directory markers")?;
    ensure!(
        (before.is_empty() || before.ends_with('\n'))
            && old.ends_with('\n')
            && (after.is_empty() || after.starts_with('\n') || after.starts_with("\r\n")),
        "directory markers must be on their own lines"
    );
    let nl = if old.starts_with("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    ensure!(old.starts_with(nl), "inline start marker");
    Ok(format!(
        "{before}{START}{nl}{nl}{}{nl}{END}{after}",
        fragment.replace('\n', nl)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pulldown_cmark::{Options, Parser, html};
    fn world() -> World {
        let mut w = World::default();
        let visitors = BTreeSet::from([token("pond", 1), token("pond", 2)]);
        for _ in 0..14 {
            w.tick(&visitors, None);
        }
        w
    }
    #[test]
    fn live_join_is_by_id_and_keeps_names_out_of_history() {
        let w = world();
        let pages=br#"[[{"login":"Zed","id":1,"avatar_url":"https://bad"},{"login":"Ada","id":2},{"login":"Waiting","id":3}]]"#;
        let md = render(&w, "pond", &pages[..]).unwrap();
        let ada = &w.ducks[w.founders[&token("pond", 2)]];
        assert!(md.contains(&format!("u/2?s=48\" width=\"22\" height=\"22\" alt=\"\"> <strong>Ada</strong> · <code>#{:03}</code>",ada.birth.id)));
        assert!(md.find(">Ada<") < md.find(">Zed<"));
        assert!(!md.contains("Waiting") && !md.contains("bad") && !w.history().contains("Ada"));
        assert!(
            md.contains("Offspring") && md.contains("Adult") && md.contains("#000 Common Mallard")
        );
        let mut out = String::new();
        html::push_html(&mut out, Parser::new_ext(&md, Options::ENABLE_GFM));
        assert_eq!(out.matches("<details>").count(), 3);
        assert_eq!(out.matches("</details>").count(), 3);
        assert_eq!(out.matches("<strong>Genome</strong>").count(), 2);
        let renamed = render(&w, "pond", &br#"[[{"login":"Renamed","id":2}]]"#[..]).unwrap();
        assert!(!renamed.contains("Zed"));
        assert!(renamed.contains(&format!("Renamed</strong> · <code>#{:03}", ada.birth.id)));
    }
    #[test]
    fn reject_bad_pages() {
        let w = world();
        for s in [
            r#"[[{"id":1,"login":"</summary>"}]]"#,
            r#"[[{"id":1,"login":"a"},{"id":1,"login":"b"}]]"#,
            r#"[[{"id":1,"login":"a"},{"id":2,"login":"A"}]]"#,
            r#"[[{"id":1,"login":"a"}],[]]"#,
            r#"[[{"id":99,"login":"a"}]]"#,
            "[]",
            "[[]]",
            "broken",
        ] {
            assert!(render(&w, "pond", s.as_bytes()).is_err());
        }
    }
    #[test]
    fn only_changes_the_directory() {
        let a = "<!-- pond:directory:start -->";
        let b = "<!-- pond:directory:end -->";
        let doc = format!("head\r\n{a}\r\n{b}\r\nend");
        let new = insert(&doc, "x\ny\n").unwrap();
        assert_eq!(new, format!("head\r\n{a}\r\n\r\nx\r\ny\r\n\r\n{b}\r\nend"));
        assert_eq!(insert(&new, "x\ny\n").unwrap(), new);
        for bad in [
            format!("{b}\n{a}"),
            format!("{a}\n{doc}"),
            format!(" {a}\n{b}"),
            format!("{a}\n{b} tail"),
            String::new(),
        ] {
            assert!(insert(&bad, "x").is_err())
        }
    }
}
