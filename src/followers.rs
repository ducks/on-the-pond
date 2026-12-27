use crate::world::token;
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{collections::BTreeSet, io::Read, time::Duration};
#[derive(Deserialize)]
struct User {
    id: u64,
}
pub fn collect(
    user: &str,
    mut fetch: impl FnMut(usize) -> Result<Vec<u8>>,
) -> Result<BTreeSet<String>> {
    let mut keys = BTreeSet::new();
    for page in 1..=51 {
        let rows: Vec<User> =
            serde_json::from_slice(&fetch(page)?).context("invalid follower page")?;
        ensure!(rows.len() <= 100, "invalid page size");
        for row in &rows {
            ensure!(
                row.id > 0 && keys.insert(token(user, row.id)),
                "inconsistent follower pages, retry"
            );
        }
        ensure!(keys.len() <= 5000, "limit of 5000 followers exceeded");
        if rows.len() < 100 {
            return Ok(keys);
        }
    }
    anyhow::bail!("incomplete pagination")
}
pub fn github(
    user: &str,
    extra: &[String],
    date: u32,
    last: u32,
    world: &crate::world::World,
) -> Result<(BTreeSet<String>, crate::activity::Activity)> {
    ensure!(
        (1..=39).contains(&user.len())
            && user.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
        "invalid GitHub handle"
    );
    let auth =
        std::env::var("GH_TOKEN").context("set GH_TOKEN for the read-only follower lookup")?;
    ensure!(
        !auth.is_empty() && auth.bytes().all(|b| b.is_ascii_graphic()),
        "invalid token"
    );
    let client = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(20))
        .redirects(0)
        .build();
    let mut requests = 0;
    let mut get = |path: &str| {
        requests += 1;
        ensure!(
            requests <= 900,
            "public scan exceeded 900 requests, census cancelled"
        );
        let url = format!("https://api.github.com/{path}");
        let r = client
            .get(&url)
            .set("User-Agent", "on-the-pond")
            .set("X-GitHub-Api-Version", "2026-03-10")
            .set("Authorization", &format!("Bearer {auth}"))
            .call()
            .map_err(|_| anyhow::anyhow!("GitHub lookup failed for {path}"))?;
        ensure!(r.status() == 200, "unexpected GitHub status for {path}");
        let mut bytes = vec![];
        r.into_reader().take(12_000_001).read_to_end(&mut bytes)?;
        ensure!(bytes.len() <= 12_000_000, "oversized GitHub response");
        Ok(bytes)
    };
    let keys = collect(user, |page| {
        get(&format!("users/{user}/followers?per_page=100&page={page}"))
    })?;
    let activity = crate::activity::collect(user, extra, date, last, world, get)?;
    Ok((keys, activity))
}
