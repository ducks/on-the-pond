![On the Pond — a flock below Mount Hood](lake/pond.gif)

# On the Pond

*If evolution was a VCS.*

One mallard. Five genes. Two parents per merge. A visitor can change every day that follows.

[Live field guide](lake/README.md) · [Live ledger](lake/history.jsonl) · [Day 65 demo](examples/pond/README.md)

The scene above updates daily. The separate day 65 demo is a synthetic field study. Its newest egg, **#080 Reedrunner**, inherited a crest from #010 Common Mallard. Its plumage traces back to #045. Its wing pattern is a new mutation. You can check the family history yourself.

## Watch it locally

From this directory with current stable Rust, a C compiler and Make, fetch the locked dependencies once. All Make targets then work offline.

```sh
cargo fetch --locked
make demo
xdg-open target/pond.html
```

You can also open target/pond.html directly. This local rendering of the generated Markdown supports light and dark themes. The GIF and expandable sections work without scripts. Open the file in its original location so relative links resolve.

```sh
pond=target/debug/on-the-pond
"$pond" --dir examples/pond show 80
"$pond" --dir examples/pond log 80
"$pond" --dir examples/pond diff 27 80
"$pond" --dir examples/pond blame 80
```

## Find your duck

On [the profile](https://github.com/ducks), expand **Find your duck** below the pond, then select your username. Each entry shows the original specimen, stage, location, ancestry, five inherited traits and up to five recent offspring. Following again brings back the same specimen, including fossil status.

The directory joins current public followers to the latest census by numeric GitHub ID. New followers appear after a census and directory refresh. Unfollowing removes a name from the current view after refresh. **Published usernames, avatar references and specimen associations remain in public Git history.** The genetic ledger itself contains no logins. Publishing the directory is a separate opt-in step for profile owners.

To generate the Markdown from a live checkout, use the GitHub CLI and the built binary. The command reads follower pages from stdin and writes Markdown to stdout without advancing the world.

```sh
gh api --paginate --slurp 'users/ducks/followers?per_page=100' | target/debug/on-the-pond directory --account ducks
```

Add `--profile PATH` to output a full README with only the directory block replaced. Put one pair of these markers on their own lines under the image.

```markdown
<!-- pond:directory:start -->
<!-- pond:directory:end -->
```

## Fork the world

Run `make timeline` with Git and a configured identity. It creates an isolated local repository under target with no remote. It commits snapshots through day six, then runs three timelines. The main branch continues as usual, new-arrival introduces visitor 424242, and release-day adds just one release. All three continue to day eight. The script replays each branch, checks that a repeated day makes no commit and prints the repository path. Inspect that directory with

```sh
git log --graph --oneline --all
git diff main new-arrival -- lake/README.md
git diff main release-day -- lake/history.jsonl
git show new-arrival:lake/history.jsonl
```

For a separate experiment, start with an unused directory. The simulated extra arrival happens on the final requested day. A second run with the same target day and no introduction is a no-op.

```sh
pond=target/debug/on-the-pond
"$pond" --dir target/experiment demo --until 6
"$pond" --dir target/experiment demo --until 7 --introduce 424242
"$pond" --dir target/experiment demo --until 90
"$pond" --dir target/experiment find 424242
"$pond" --dir target/experiment check
```

## What changed the pond?

The daily census combines the account’s public event feed across GitHub with incoming activity on every public repository the account owns, including forks. Include other public projects with repeated `--repo owner/name` flags or the comma-separated POND_REPOSITORIES workflow variable. For example, add an organization project if you also want actions by its other contributors. The account’s own public actions there are already covered by the account feed.

| Signal | Effect |
| --- | --- |
| New follower | One founder egg per account, ever |
| Push, ref deletion or an unfamiliar public event type | Expanding ripples |
| Star or a repository becoming public | Fireflies above the lake |
| New ref or repository, wiki edit or membership change | Lily pads and extra nesting cover |
| Issues, comments or discussions | Rain |
| PR activity or reviews | Lily pads and extra nesting cover |
| Fork | Adults prefer a mate from another habitat |
| Release or confirmed PR merge | A shooting star and one extra opportunity to lay an egg |

Every distinct public event contributes to the daily seed used for water patterns, parent selection and mutation. Population and visual effects are bounded. A busy day can add at most eight wild nesting spaces and one extra egg. When a new pairing produces a duck, the changed genome can be passed down for generations. Expand **What changed the pond?** in the field guide to see counts and effects. Events affect the ecosystem collectively. They do not require the actor to be a follower.

Try injecting synthetic activity on the last day of a new experiment. The demo has a background event stream, so these are additional events. Run `demo --help` for the full list.

```sh
target/debug/on-the-pond --dir target/storm demo --until 21 --event star --event discussion --event release
xdg-open target/storm/pond.gif
```

The first scan includes today and the previous two UTC dates. Later scans overlap the previous census by two UTC dates to catch delayed entries. The ledger deduplicates event IDs across pages, feeds and days. It keeps a digest and category for each event, with no event body, account name, repository name or commit message. Digests are pseudonymous and can be matched to known public event IDs. The github-actions[bot] actor is ignored to prevent the pond feeding on its own commits. Earlier follower-only days replay unchanged.

GitHub’s [Events API](https://docs.github.com/en/rest/activity/events) exposes [selected public activity](https://docs.github.com/en/rest/using-the-rest-api/github-event-types). One push can contain many commits. Private work, local Git operations, page views and reactions without an event are invisible. Unusually delayed events may be missed. A feed holds at most 300 entries from the last 30 days. The guide warns when a requested window fills that limit or a census gap exceeds 30 days. Paging can race concurrent activity. A request error, invalid page, or exhausted 900-request budget aborts the census before saving. Each repository costs at least one request. For very large accounts review the API budget before enabling automation.

## How inheritance works

- **Root.** Specimen #000 starts on day one. Every new visitor forks this reference genome, even after the original mallard dies.
- **Fork.** The first sighting of a public numeric account ID creates a deterministic five-byte genome. Departures leave the lineage intact. Following again cannot mint a second egg.
- **Merge.** Adults prefer mates in their habitat. A wild egg takes two genes from each parent. The remaining gene changes to a value neither parent carries. Genome blame follows the actual crossover even when both parents have an identical allele.
- **Selection.** A new egg becomes a duckling the next day and reaches maturity at age five. Longevity ranges from 48 to 83 days. Every 12 days the habitat shifts and carrying capacity changes. Normally at most one wild egg appears per day. A merge or release can unlock a second. Founder arrivals do not consume the wild breeding allowance.
- **Record.** history.jsonl records one line per day with arrival and departure tokens, births, parents, alleles and losses. Biological revision hashes identify birth records. Git commit IDs identify repository snapshots. A single snapshot can contain many births. The source file records the account and last census date, or demo and zero for synthetic worlds.
- **Replay.** The program reconstructs the world and checks every recorded generation before changing it. The check command also compares the guide and all 16 GIF frames byte for byte. The render command restores generated files from a valid ledger. Git supplies the historical baseline if the ledger itself is damaged. Keep one writer per directory. Files are replaced individually, and Git records all four together.

The eight plumage varieties, four habitats and seasons are fictional. Rust draws up to 11 residents per frame, including the living root and prioritizing new arrivals. The directory lists the newest 64 living residents. The complete ledger is retained, so repository and replay costs grow with time. Each day adds an animated binary to Git history.

## Optional GitHub deployment

This directory is intended to be the root of a standalone ducks/on-the-pond repository. The workflows are inactive inside a subdirectory. Nothing requires changing the live profile to try the demo.

1. Review the source and workflows before making the project available at the root of a GitHub repository. Start without a lake directory. Never use examples/pond as the live directory.
2. Decide whether to record followers. A census includes **existing public followers** on its first run. The ledger discards usernames and raw account IDs, but the deterministic tokens can be matched to public IDs. Arrival and departure observations persist in Git, even after unfollowing. They are pseudonymous. Disclose this before activation, including before a public workflow preview.
3. Set the Actions variable POND_ACCOUNT to the account to watch, for example ducks. Optionally set POND_REPOSITORIES to extra public owner/name pairs separated by commas without spaces. Leave POND_WRITE and POND_ENABLED unset. Manually dispatch Pond census on the default branch with initialize selected. Review the diff and short-lived census artifact. A preview publishes workflow output to repository readers but makes no commit.
4. To record the first day, set POND_WRITE to true and repeat the initial dispatch once. After that, leave initialize off. Set POND_ENABLED to true to allow the daily run at 09:37 UTC. Each successful new UTC date advances one day. Missed runs do not fabricate past sightings. Very short follows between samples can be missed.
5. The read job checks public follower and activity feeds and replays state. Only the opt-in write job has contents-write permission. It uses the repository token to commit four fixed lake paths with an expected branch tip. A racing commit or branch protection can prevent the update. Check the latest tip and rerun, or apply the reviewed artifact through a pull request. Never merge conflicting ledgers by concatenating lines.
6. After a live GIF exists, optionally embed it in a profile README with the Markdown below. Substitute the repository and default branch if needed. GitHub image caching may delay updates. The full guide lives at lake/README.md in the pond repository.

```md
![On the Pond — a living flock below Mount Hood](https://raw.githubusercontent.com/ducks/on-the-pond/main/lake/pond.gif)

Follow me to introduce one duck at the next census. Public project activity also shapes the pond. Pseudonymous records of arrivals, departures and public events persist in Git.
```

For a read-only GitHub lookup with local output, set GH_TOKEN in your environment and choose a new directory. Running this command writes the local census. It cannot publish it.

```sh
target/debug/on-the-pond --dir target/live-review census --github ducks --date "$(date -u +%Y%m%d)" --init
```

For subsequent dates omit --init. The fixed GitHub endpoint uses pages of 100, a 5,000-follower ceiling, bounded response sizes, timeouts and no redirect following. A failed or duplicate page aborts the run. The public API provides a paginated view, so changes during a census can affect results. Demo and live histories stay in separate output directories.

Disable the workflow and unset both switches to stop updates. Restore all four lake files from the same known good Git revision if needed. Removing the image from a profile does not erase published history.

## Development

`make check` runs formatting, strict Clippy, synthetic tests and a replay of the example. `make release` builds a local optimized binary. Keep existing histories replayable when changing genetics. Introduce a versioned migration before changing the rules. No software or art license has been applied.

GitHub references include the [followers endpoint](https://docs.github.com/en/rest/users/followers#list-followers-of-a-user), [scheduled workflows](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#schedule) and [branch commit inputs](https://docs.github.com/en/graphql/reference/commits#createcommitonbranchinput).
