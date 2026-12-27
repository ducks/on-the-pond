use crate::world::{LOCI, World, describe};
use std::{collections::BTreeMap, fmt::Write};
fn count(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}
pub fn guide(w: &World, source: &str, offline: bool) -> String {
    let mut s = String::from("![On the Pond — ducks beneath Mount Hood at sunset](pond.gif)\n\n");
    let day = w.day();
    let mut species = BTreeMap::new();
    for &i in &w.living {
        *species.entry(w.ducks[i].name()).or_insert(0) += 1;
    }
    let generation = w.ducks.iter().map(|d| d.generation).max().unwrap();
    writeln!(
        s,
        "**Day {day:03}** · {} · {} · {} · {}\n",
        w.season(),
        count(w.living.len(), "resident"),
        if species.len() == 1 {
            "1 variety".to_string()
        } else {
            format!("{} varieties", species.len())
        },
        count(generation as usize, "generation")
    )
    .unwrap();
    if offline {
        s.push_str("_Offline field study · All arrivals and events are synthetic._\n\n")
    } else {
        writeln!(s,"Follow **{source}** on GitHub to introduce a lineage on the next census. One egg per account, ever.\n").unwrap();
    }
    if let Some(activity) = w.days.last().and_then(|day| day.activity.as_ref()) {
        let feeds = if offline {
            "The demo simulates"
        } else {
            "The census checked"
        };
        writeln!(
            s,
            "<details>\n<summary><strong>What changed the pond?</strong> · {}</summary>\n",
            count(activity.events.len(), "new event")
        )
        .unwrap();
        writeln!(s,"{feeds} one account feed and {}. Each distinct event influences today's mating pairs when adults can breed.\n",count(activity.repositories,"public repository feed")).unwrap();
        if activity.gap || activity.limited_feeds > 0 {
            s.push_str("**Partial coverage.** The gap between visits or a full GitHub timeline may have hidden events.\n\n");
        }
        if !activity.events.is_empty() {
            s.push_str("| Activity | Count | Effect |\n| --- | ---: | --- |\n");
            for (kind, n) in activity.counts() {
                writeln!(s, "| {} | {n} | {} |", kind.label(), kind.effect()).unwrap();
            }
            s.push('\n');
        }
        s.push_str("</details>\n\n");
    }
    s.push_str("### If evolution was a VCS\n\nIt began with one ordinary mallard. Each arrival forks its genome. Each wild hatchling merges two branches and changes a single trait. Even extinct lines stay in the [record](history.jsonl).\n\n");
    if let Some(d) = w.ducks.iter().rev().find(|d| d.birth.parents.len() == 2) {
        let a = &w.ducks[d.birth.parents[0]];
        let b = &w.ducks[d.birth.parents[1]];
        let k = w.mutation(d.birth.id).unwrap();
        writeln!(
            s,
            "**Latest merge** &nbsp; `{}` · Day {}\n\n```text\n{}\n├── {}\n└── {}\n```\n",
            &d.birth.revision[..8],
            d.born,
            d.label(),
            a.label(),
            b.label()
        )
        .unwrap();
        writeln!(s, "The new egg inherited four traits. Its **{}** allele mutated from `{:02x}` to `{:02x}`.\n",
            LOCI[k],a.birth.genes[k],d.birth.genes[k]).unwrap();
        s.push_str("<details>\n<summary><strong>Genome blame</strong> · Who passed down each trait?</summary>\n\n| Trait | Allele | First carrier in this line |\n| --- | --- | --- |\n");
        for (i, name) in LOCI.iter().enumerate() {
            let origin = &w.ducks[w.blame(d.birth.id, i)];
            writeln!(
                s,
                "| {name} | `{:02x}` | {} |",
                d.birth.genes[i],
                origin.label()
            )
            .unwrap();
        }
        s.push_str("\n</details>\n\n");
    }
    s.push_str("<details>\n<summary><strong>Field guide</strong> · Current population</summary>\n\n| Variety | Alive |\n| --- | ---: |\n");
    for (name, count) in species {
        writeln!(s, "| {name} | {count} |").unwrap()
    }
    s.push_str("\n</details>\n\n<details>\n<summary><strong>Resident directory</strong> · Newest first</summary>\n\n| Specimen | Stage | Location | Revision |\n| --- | --- | --- | --- |\n");
    for &i in w.living.iter().rev().take(64) {
        let d = &w.ducks[i];
        writeln!(
            s,
            "| {} | {} | {} | `{}` |",
            d.label(),
            d.stage(day),
            d.site(day),
            &d.birth.revision[..8]
        )
        .unwrap()
    }
    s.push_str("\n</details>\n\n<details>\n<summary><strong>Field notes</strong> · Last seven days</summary>\n\n");
    for record in w.days.iter().rev().take(7) {
        let action = match record.day % 12 {
            0 => "The season turned. The flock moved one habitat east.",
            _ if record.births.is_empty() => "No new eggs today.",
            _ => "Fresh eggs in the reeds.",
        };
        let events = record.activity.as_ref().map_or_else(String::new, |a| {
            format!(" · {}", count(a.events.len(), "event"))
        });
        writeln!(
            s,
            "- **Day {}** · {action} {}, {}{events}.",
            record.day,
            count(record.arrivals.len(), "arrival"),
            count(record.deaths.len(), "death")
        )
        .unwrap()
    }
    s.push_str("\n</details>\n\n<details>\n<summary><strong>Fossil record</strong> · Recent losses</summary>\n\n");
    if w.living.len() == w.ducks.len() {
        s.push_str("No fossils yet.\n")
    }
    for d in w
        .days
        .iter()
        .rev()
        .flat_map(|day| day.deaths.iter().map(|&i| &w.ducks[i]))
        .take(12)
    {
        writeln!(
            s,
            "- {} · days {}–{} · generation {}",
            d.label(),
            d.born,
            d.died.unwrap(),
            d.generation
        )
        .unwrap()
    }
    s.push_str("\n</details>\n\n<details>\n<summary><strong>How the pond works</strong></summary>\n\nRust replays the ledger and paints 16 frames with up to 11 residents. The scene changes on each census. The registry includes ducks outside the frame. The root was\n\n```text\n");
    writeln!(s, "{}\n```\n\n</details>", describe(&w.ducks[0]).trim_end()).unwrap();
    s
}
