#!/usr/bin/env bash
# Local-only, disposable Git experiment. Honor the operator's configured identity.
set -euo pipefail
bin=$PWD/target/debug/on-the-pond
repo=$(mktemp -d "$PWD/target/timeline.XXXXXXXX")
cd "$repo"
git init --quiet -b main
git var GIT_AUTHOR_IDENT >/dev/null
git var GIT_COMMITTER_IDENT >/dev/null
record_day() {
    "$bin" demo --until "$@"
    git add -- lake/README.md lake/history.jsonl lake/source lake/pond.gif
    if ! git diff --cached --quiet; then
        git commit -qm "Pond day $1 · $(wc -l <lake/history.jsonl) census records"
    fi
}
record_day 1
record_day 6
git branch new-arrival
git branch release-day
record_day 7
record_day 8
record_day 8
test "$(git rev-list --count HEAD)" = 4
git switch -q new-arrival
record_day 7 --introduce 424242
record_day 8
"$bin" find 424242
"$bin" check
test "$(git merge-base main new-arrival)" = "$(git rev-parse main~2)"
if git diff --quiet main -- lake/history.jsonl; then exit 1; fi
git switch -q release-day
record_day 7 --event release
record_day 8
"$bin" check
test "$(git merge-base main release-day)" = "$(git rev-parse main~2)"
if git diff --quiet main -- lake/pond.gif; then exit 1; fi
git switch -q main
"$bin" check
test -z "$(git status --porcelain)"
git log --oneline --graph --all
echo "Explore all three histories in $repo"
