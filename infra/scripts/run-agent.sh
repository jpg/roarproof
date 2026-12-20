#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Runs one agent task unattended on the dev box, in its own checkout, pushes the
# agent's branch, and stops the instance once no other run is active.
# launch-task.sh makes the checkout (~/runs/<id>/roarproof, with ~/rattle linked
# beside it as ../rattle) and starts this script from it, through SSM.
#
#   infra/scripts/run-agent.sh docs/tasks/01-dialect-spike.md [max-hours]
#
# Several runs may be active at once, up to MAX_RUNS (default: one per 4 vCPUs).
# Each gets an equal share of the CPUs and memory for Bazel, and all share one
# Bazel disk cache. EXCLUSIVE=1 makes a run that refuses to start beside others,
# and that others refuse to start beside (for timing measurements).
# NO_SHUTDOWN=1 keeps the box running after the last run.
set -euo pipefail

task="${1:?usage: run-agent.sh docs/tasks/<file>.md [max-hours]}"
max_hours="${2:-6}"
repo="$(cd "$(dirname "$0")/../.." && pwd)"
run_dir="$(dirname "$repo")"
logs="$HOME/agent-logs"
state="${ROARPROOF_STATE:-/tmp}"
active="$state/roarproof-runs"            # one file per active run
marker="$state/roarproof-agent.running"   # the idle check's marker, kept while any run is active
stamp="$(date -u +%Y%m%dT%H%M%SZ)"
name="$(basename "$task" .md)"
id="${name}-${stamp}"
branch="agent/${id}"
log="$logs/${id}"
nproc="$(nproc)"
max_runs="${MAX_RUNS:-$(( nproc / 4 > 0 ? nproc / 4 : 1 ))}"

export PATH="$HOME/.rattle/bin:$HOME/.local/bin:$PATH"
mkdir -p "$logs" "$active"

case "$run_dir" in
  "$HOME"/runs/?*) ;;
  *) echo "run-agent.sh runs from a checkout under ~/runs, made by launch-task.sh" >&2; exit 2 ;;
esac

# Register this run, or refuse.
exec 9>"$state/roarproof-runs.lock"
flock 9
count="$(find "$active" -type f | wc -l)"
reason=""
if [ -n "$(find "$active" -name 'EXCLUSIVE-*' -print -quit)" ]; then
  reason="an exclusive run is active"
elif [ "${EXCLUSIVE:-0}" = 1 ] && [ "$count" -gt 0 ]; then
  reason="it is exclusive, and $count other runs are active"
elif [ "$count" -ge "$max_runs" ]; then
  reason="$count runs are active (MAX_RUNS=$max_runs)"
fi
if [ -n "$reason" ]; then
  echo "$(date -u +%FT%TZ) refused $task: $reason" >>"$logs/launch.log"
  flock -u 9
  rm -rf "$run_dir"
  exit 1
fi
if [ "${EXCLUSIVE:-0}" = 1 ]; then slot="$active/EXCLUSIVE-$id"; else slot="$active/$id"; fi
touch "$slot" "$marker"
# A run that just ended may have scheduled a shutdown: cancel it.
sudo shutdown -c >/dev/null 2>&1 || true
flock -u 9

pushed=0
finish() {
  status=$?
  if (cd "$repo" && git push -u origin "$branch") >>"$log.runner" 2>&1; then
    pushed=1
  else
    echo "push failed; the checkout is kept in $run_dir" >>"$log.runner"
  fi
  echo "finished $(date -u +%FT%TZ) with status $status" >>"$log.runner"
  # This run's Bazel output base is no use to any other run: free it. The disk
  # cache is shared and stays.
  if [ "$pushed" = 1 ]; then
    (cd "$repo" && bazel clean --expunge) >>"$log.runner" 2>&1 || true
    rm -rf "$run_dir"
  else
    (cd "$repo" && bazel shutdown) >>"$log.runner" 2>&1 || true
  fi
  flock 9
  rm -f "$slot"
  if [ -z "$(find "$active" -type f -print -quit)" ]; then
    rm -f "$marker"
    # Nothing else is running, so the shared disk cache can be trimmed safely.
    cache="$HOME/.cache/bazel-disk"
    if [ -d "$cache" ] && [ "$(du -sm "$cache" | cut -f1)" -gt "${DISK_CACHE_MAX_MB:-30000}" ]; then
      rm -rf "$cache"
    fi
    if [ "${NO_SHUTDOWN:-0}" != 1 ]; then
      sudo shutdown -h +1 "roarproof: the last agent run finished"
    fi
  fi
  flock -u 9
}
trap finish EXIT

echo "task $task, branch $branch, run $run_dir, started $(date -u +%FT%TZ)" >"$log.runner"

# Bazel: a share of the box for each run, and one disk cache for all of them.
# .bazelrc imports user.bazelrc, which .gitignore leaves out of commits.
mem_mb="$(awk '/MemTotal/ { print int($2 / 1024) }' /proc/meminfo)"
cat >"$repo/user.bazelrc" <<EOF
build --disk_cache=$HOME/.cache/bazel-disk
build --local_resources=cpu=$(( nproc / max_runs > 0 ? nproc / max_runs : 1 ))
build --local_resources=memory=$(( mem_mb * 8 / 10 / max_runs ))
EOF

# Always use the Claude subscription token: never Bedrock, Vertex or an API key.
unset CLAUDE_CODE_USE_BEDROCK CLAUDE_CODE_USE_VERTEX CLAUDE_CODE_USE_FOUNDRY \
  ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN ANTHROPIC_BASE_URL
CLAUDE_CODE_OAUTH_TOKEN="$(aws ssm get-parameter --name /roarproof/claude-oauth-token \
  --with-decryption --query Parameter.Value --output text)"
export CLAUDE_CODE_OAUTH_TOKEN

cd "$repo"
git switch -q -c "$branch" origin/main

prompt="Read CLAUDE.md, then carry out the task in ${task}. Commit your work on the \
current branch as you go. Finish by writing and committing the report the task asks for. \
You run unattended for up to ${max_hours} hours and nobody can approve a command. If a \
command is refused, find an allowed way: one simple command per call, the Write and Edit \
tools for files (they create folders), and infra/scripts/measure.sh for timed builds. \
Stop early only when the task is done or truly blocked, and check the time with date."

allowed='Bash(bazel *),Bash(./bazel-bin/*),Bash(bazel-bin/*),Bash(rattle *),Bash(rattle-run *),'
allowed+='Bash(rattle-bazel-setup *),Bash(git add *),Bash(git commit *),Bash(git mv *),'
allowed+='Bash(git rm *),Bash(git clone *),Bash(curl *),Bash(tar *),Bash(time *),Bash(timeout *),'
allowed+='Bash(/usr/bin/time *),Bash(taskset *),Bash(infra/scripts/measure.sh *),'
allowed+='Bash(mkdir *),Bash(cp *),Bash(mv *),Bash(ls *),Bash(cat *),Bash(head *),Bash(tail *),'
allowed+='Bash(find *),Bash(grep *),Bash(rg *),Bash(wc *),Bash(sort *),Bash(diff *),Bash(cd *),'
allowed+='Bash(echo *),Bash(date *),Bash(date),Bash(nproc),Bash(free *),Bash(sha256sum *),'
allowed+='Bash(git status *),Bash(git status),Bash(git log *),Bash(git diff *),Bash(git show *)'

set +e
timeout "${max_hours}h" claude -p "$prompt" \
  --add-dir "$HOME/rattle" \
  --add-dir "$run_dir/rattle" \
  --model claude-opus-5-5 \
  --permission-mode acceptEdits \
  --permission-prompts none \
  --allowedTools "$allowed" \
  --output-format stream-json --verbose \
  >"$log.jsonl" 2>"$log.err"
agent_status=$?
set -e
echo "agent exited with $agent_status" >>"$log.runner"
