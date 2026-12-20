#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Runs one agent task unattended on the dev box, pushes the agent's branch, then
# stops the instance. launch-task.sh starts this through SSM.
#
#   infra/scripts/run-agent.sh docs/tasks/01-dialect-spike.md [max-hours]
#
# Set NO_SHUTDOWN=1 to keep the box running afterwards.
set -euo pipefail

task="${1:?usage: run-agent.sh docs/tasks/<file>.md [max-hours]}"
max_hours="${2:-6}"
repo="$HOME/roarproof"
logs="$HOME/agent-logs"
marker=/tmp/roarproof-agent.running
stamp="$(date -u +%Y%m%dT%H%M%SZ)"
name="$(basename "$task" .md)"
branch="agent/${name}-${stamp}"
log="$logs/${name}-${stamp}"

export PATH="$HOME/.rattle/bin:$HOME/.local/bin:$PATH"
mkdir -p "$logs"
touch "$marker"

finish() {
  status=$?
  cd "$repo" && git push -u origin "$branch" >>"$log.runner" 2>&1 || echo "push failed" >>"$log.runner"
  echo "finished $(date -u +%FT%TZ) with status $status" >>"$log.runner"
  rm -f "$marker"
  if [ "${NO_SHUTDOWN:-0}" != 1 ]; then
    sudo shutdown -h +1 "roarproof: agent run finished"
  fi
}
trap finish EXIT

echo "task $task, branch $branch, started $(date -u +%FT%TZ)" >"$log.runner"

# Always use the Claude subscription token: never Bedrock, Vertex or an API key.
unset CLAUDE_CODE_USE_BEDROCK CLAUDE_CODE_USE_VERTEX CLAUDE_CODE_USE_FOUNDRY \
  ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN ANTHROPIC_BASE_URL
CLAUDE_CODE_OAUTH_TOKEN="$(aws ssm get-parameter --name /roarproof/claude-oauth-token \
  --with-decryption --query Parameter.Value --output text)"
export CLAUDE_CODE_OAUTH_TOKEN

cd "$repo"
git fetch -q origin
git switch -q --discard-changes -c "$branch" origin/main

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
  --model claude-opus-5-5 \
  --permission-mode acceptEdits \
  --permission-prompts none \
  --allowedTools "$allowed" \
  --output-format stream-json --verbose \
  >"$log.jsonl" 2>"$log.err"
agent_status=$?
set -e
echo "agent exited with $agent_status" >>"$log.runner"
