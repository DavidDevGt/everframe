#!/usr/bin/env bash
# Keep the Gitea mirror (origin) and canonical GitHub (github) `main` in sync.
# Fast-forward only: it never rewrites history and aborts if the two diverged.
# See docs/contributing/branching.md.
set -euo pipefail

CANONICAL=github
MIRROR=origin
BRANCH=main

die() { echo "sync-mirror: $*" >&2; exit 1; }

git diff --quiet && git diff --cached --quiet \
  || die "working tree has uncommitted changes; commit or stash first"

git fetch --tags "$CANONICAL"
git fetch --tags "$MIRROR"

can="$CANONICAL/$BRANCH"
mir="$MIRROR/$BRANCH"

if [ "$(git rev-parse "$can")" = "$(git rev-parse "$mir")" ]; then
  echo "sync-mirror: already in sync at $(git rev-parse --short "$can")"
  exit 0
fi

if git merge-base --is-ancestor "$mir" "$can"; then
  # Normal case: GitHub is ahead; fast-forward local main, then push to the mirror.
  git switch "$BRANCH"
  git merge --ff-only "$can"
  git push --follow-tags "$MIRROR" "$BRANCH"
elif git merge-base --is-ancestor "$can" "$mir"; then
  # Outage case: work was merged on Gitea; bring it back to GitHub.
  git switch "$BRANCH"
  git merge --ff-only "$mir"
  git push --follow-tags "$CANONICAL" "$BRANCH"
else
  die "$can and $mir have diverged; resolve with a reviewed merge (no force-push)"
fi
echo "sync-mirror: done, both remotes at $(git rev-parse --short "$BRANCH")"
