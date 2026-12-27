use super::*;
use std::collections::BTreeSet;

#[test]
fn lineage_is_a_dag_with_one_mutation_per_merge() {
    let mut w = World::default();
    demo(&mut w, 180, None, &[]);
    assert_eq!(w.ducks[0].label(), "#000 Common Mallard");
    assert!(w.ducks[0].died.is_some());
    assert!(w.ducks.iter().any(|d| d.generation > 1 && d.born > 100));
    for d in &w.ducks {
        let i = d.birth.id;
        assert!(w.ancestors(i).contains(&0));
        assert!(d.birth.parents.iter().all(|&p| p < i));
        if let [a, b] = d.birth.parents[..] {
            assert_ne!(a, b);
            let mutations = (0..5)
                .filter(|&k| {
                    ![w.ducks[a].birth.genes[k], w.ducks[b].birth.genes[k]]
                        .contains(&d.birth.genes[k])
                })
                .count();
            assert_eq!(mutations, 1);
            for k in 0..5 {
                let origin = w.blame(i, k);
                assert_eq!(w.ducks[origin].birth.genes[k], d.birth.genes[k]);
                assert_eq!(origin == i, w.mutation(i) == Some(k));
                assert!(w.ancestors(i).contains(&origin));
            }
            for p in [a, b] {
                assert!(w.ducks[p].died.is_none_or(|death| death > d.born));
            }
        }
    }
}
#[test]
fn replay_rejects_corruption() {
    let mut w = World::default();
    demo(&mut w, 65, None, &[]);
    let data = w.history();
    assert_eq!(World::replay(&data).unwrap().history(), data);
    assert!(World::replay(&data.replace("\"day\":5,", "\"day\":8,")).is_err());
    assert!(World::replay(&data.replacen("\"genes\":[0", "\"genes\":[1", 1)).is_err());
    assert!(World::replay(data.trim()).is_err());
    assert!(World::replay("").is_err());
}
#[test]
fn branches_share_a_prefix() {
    let mut w = World::default();
    demo(&mut w, 10, None, &[]);
    let mut branch = World::replay(&w.history()).unwrap();
    demo(&mut w, 11, None, &[]);
    demo(&mut branch, 11, Some(424242), &[]);
    assert_eq!(w.days[..10], branch.days[..10]);
    assert_ne!(w.days[10], branch.days[10]);
    assert!(branch.founders.contains_key(&token("demo", 424242)));
}
#[test]
fn refollow_preserves_the_original_line() {
    let mut w = World::default();
    let keys = BTreeSet::from([token("example", 7)]);
    w.tick(&keys, None);
    assert_eq!(w.ducks[1].stage(1), "Egg");
    w.tick(&BTreeSet::new(), None);
    w.tick(&keys, None);
    assert_eq!(w.ducks[1].stage(3), "Duckling");
    assert_eq!(w.founders.len(), 1);
    assert!(w.days[2].births.is_empty());
    assert_eq!(World::replay(&w.history()).unwrap().founders, w.founders);
}
#[test]
fn synthetic_follower_pages_ignore_names_and_abort_on_error() {
    let page = serde_json::to_vec(
        &(1..=100)
            .map(|id| serde_json::json!({"id":id,"login":"</details>"}))
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let keys = followers::collect("example", |i| {
        Ok(if i == 1 {
            page.clone()
        } else {
            br#"[{"id":101}]"#.to_vec()
        })
    })
    .unwrap();
    assert_eq!(keys.len(), 101);
    let mut w = World::default();
    w.tick(&keys, None);
    assert!(!w.history().contains("details"));
    assert!(followers::collect("example", |_| Ok(page.clone())).is_err());
    assert!(
        followers::collect("example", |i| if i == 1 {
            Ok(page.clone())
        } else {
            anyhow::bail!("timeout")
        })
        .is_err()
    );
    assert!(followers::collect("example", |_| Ok(b"[{}]".to_vec())).is_err());
}
#[test]
fn gif_and_readme_match_the_ledger() {
    let (w, source, date) = read(Path::new("examples/pond")).unwrap();
    assert_eq!((source.as_str(), date), ("demo", 0));
    let mut expected = World::default();
    demo(&mut expected, 65, None, &[]);
    assert_eq!(expected.history(), w.history());
    let bytes = art::gif(&w).unwrap();
    let mut decoder = gif::DecodeOptions::new().read_info(&bytes[..]).unwrap();
    assert_eq!((decoder.width(), decoder.height()), (960, 384));
    let mut count = 0;
    while let Some(frame) = decoder.read_next_frame().unwrap() {
        assert_eq!(frame.delay, 15);
        if count > 0 {
            assert!(frame.buffer.contains(&255));
            assert!(frame.buffer.iter().any(|&v| v != 255));
        }
        count += 1;
    }
    assert_eq!(count, 16);
    assert_eq!(fs::read("examples/pond/pond.gif").unwrap(), bytes);
    let guide = guide::guide(&w, &source, true);
    assert_eq!(
        guide,
        fs::read_to_string("examples/pond/README.md").unwrap()
    );
    assert_eq!(
        guide.matches("<details>").count(),
        guide.matches("</details>").count()
    );
}

fn event(id: u64, kind: &str) -> serde_json::Value {
    serde_json::json!({"id":id.to_string(),"type":kind,"created_at":"2026-05-04T14:00:00Z","public":true,"actor":{"login":"ignore-this-account"},"payload":{"title":"<img src='tracking'>","body":"ignore-this-text"}})
}
#[test]
fn overlapping_public_feeds_and_delayed_events() {
    use activity::Kind::*;
    use serde_json::json;
    let mut w = World::default();
    let repo = json!({"private":false,"visibility":"public","full_name":"example/one"});
    let private = json!({"private":true,"visibility":"private","full_name":"example/hidden"});
    let org = json!({"private":false,"visibility":"public","full_name":"group/work"});
    let mut old = event(97, "PushEvent");
    old["created_at"] = json!("2026-04-01T00:00:00Z");
    let mut bot = event(98, "PushEvent");
    bot["actor"]["login"] = json!("github-actions[bot]");
    let mut hidden = event(99, "PushEvent");
    hidden["public"] = json!(false);
    let fetch = |path: &str| {
        let rows = match path.split('?').next().unwrap() {
            "users/example/repos" => json!([repo, private]),
            "users/example/events/public" => json!([
                event(1, "PushEvent"),
                event(2, "ForkEvent"),
                old,
                bot,
                hidden
            ]),
            "repos/example/one/events" => json!([event(1, "PushEvent"), event(3, "WatchEvent")]),
            "repos/group/work" => org.clone(),
            "repos/group/work/events" => json!([event(4, "UnexpectedEvent")]),
            _ => panic!("unexpected request {path}"),
        };
        Ok(serde_json::to_vec(&rows)?)
    };
    let extra = ["group/work".to_string(), "example/one".to_string()];
    let day = activity::collect("example", &extra, 20260505, 0, &w, fetch).unwrap();
    assert_eq!(day.repositories, 2);
    assert_eq!(day.events.len(), 4);
    for k in [Fork, Star, Push, Other] {
        assert_eq!(day.count(&[k]), 1)
    }
    w.tick(&BTreeSet::new(), Some(day.clone()));
    let next = activity::collect("example", &extra, 20260506, 20260505, &w, fetch).unwrap();
    assert!(next.events.is_empty());
    let late = activity::collect("example", &[], 20260506, 20260505, &w, |p| {
        if p.contains("events/public") {
            Ok(serde_json::to_vec(&[event(5, "IssueCommentEvent")])?)
        } else {
            fetch(p)
        }
    })
    .unwrap();
    assert_eq!(late.count(&[Comment]), 1);
    let record = w.history();
    for raw in ["ignore-this", "tracking", "example/one", "UnexpectedEvent"] {
        assert!(!record.contains(raw))
    }
    w.tick(&BTreeSet::new(), Some(day));
    assert!(World::replay(&w.history()).is_err());
}

#[test]
fn all_event_classes_and_merge_variants() {
    use activity::Kind::*;
    let kinds = [
        ("PushEvent", Push),
        ("CreateEvent", Create),
        ("DeleteEvent", Delete),
        ("WatchEvent", Star),
        ("ForkEvent", Fork),
        ("IssuesEvent", Issue),
        ("IssueCommentEvent", Comment),
        ("CommitCommentEvent", Comment),
        ("DiscussionEvent", Discussion),
        ("DiscussionCommentEvent", Discussion),
        ("PullRequestReviewEvent", Review),
        ("PullRequestReviewCommentEvent", Review),
        ("PullRequestEvent", Pull),
        ("ReleaseEvent", Release),
        ("GollumEvent", Wiki),
        ("MemberEvent", Member),
        ("PublicEvent", Public),
        ("NewEvent", Other),
    ];
    let mut rows: Vec<_> = kinds
        .iter()
        .enumerate()
        .map(|(i, (name, _))| event(i as u64, name))
        .collect();
    for (n, payload) in [
        serde_json::json!({"action":"merged"}),
        serde_json::json!({"action":"closed","pull_request":{"merged":true}}),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = event(50 + n as u64, "PullRequestEvent");
        e["payload"] = payload;
        rows.push(e)
    }
    let a = activity::collect("example", &[], 20260505, 0, &World::default(), |p| {
        if p.contains("/repos?") {
            Ok(b"[]".to_vec())
        } else {
            Ok(serde_json::to_vec(&rows)?)
        }
    })
    .unwrap();
    assert_eq!(a.events.len(), rows.len());
    assert_eq!(a.count(&[Merge]), 2);
    for (_, kind) in kinds {
        assert!(a.count(&[kind]) > 0)
    }
    assert!(a.bonus() == 1 && a.cover() > 0);
}

#[test]
fn bounded_scan_and_invalid_pages() {
    let w = World::default();
    let a = activity::collect("example", &[], 20260505, 20260301, &w, |p| {
        if p.contains("/repos?") {
            return Ok(b"[]".to_vec());
        }
        let page = p.rsplit("page=").next().unwrap().parse::<u64>()?;
        Ok(serde_json::to_vec(
            &(0..100)
                .map(|i| event(i + page * 100, "PushEvent"))
                .collect::<Vec<_>>(),
        )?)
    })
    .unwrap();
    assert_eq!(a.events.len(), 300);
    assert_eq!(a.limited_feeds, 1);
    assert!(a.gap);
    assert!(
        activity::collect("example", &[], 20260505, 0, &w, |p| {
            if p.contains("/repos?") {
                Ok(b"[]".to_vec())
            } else {
                anyhow::bail!("rate limited")
            }
        })
        .is_err()
    );
    assert!(
        activity::collect("example", &["../../bad".into()], 20260505, 0, &w, |_| Ok(
            b"[]".to_vec()
        ))
        .is_err()
    );
    assert!(activity::collect("example", &[], 20260505, 0, &w, |_| Ok(b"[{}]".to_vec())).is_err());
    assert!(activity::parse_date(20260229).is_err());
}
#[test]
fn legacy_history_and_activity_divergence() {
    use activity::Kind;
    let legacy = include_str!("../tests/fixtures/legacy.jsonl");
    let mut a = World::replay(legacy).unwrap();
    assert_eq!(a.history(), legacy);
    let mut b = World::replay(legacy).unwrap();
    demo(&mut a, 8, None, &[]);
    demo(&mut b, 8, None, &[Kind::Release]);
    let wild = |w: &World| {
        w.days
            .last()
            .unwrap()
            .births
            .iter()
            .filter(|b| b.parents.len() == 2)
            .count()
    };
    assert_eq!(wild(&a), 1);
    assert_eq!(wild(&b), 2);
    assert_ne!(a.days.last().unwrap().births, b.days.last().unwrap().births);
    assert!(b.history().starts_with(legacy));
    assert_eq!(World::replay(&b.history()).unwrap().history(), b.history());
    assert_ne!(art::gif(&a).unwrap(), art::gif(&b).unwrap());
}
