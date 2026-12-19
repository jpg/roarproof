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
current branch as you go. Finish by writing and committing the report the task asks for."

allowed='Bash(bazel *),Bash(./bazel-bin/*),Bash(bazel-bin/*),Bash(rattle *),Bash(rattle-run *),'
allowed+='Bash(rattle-bazel-setup *),Bash(git add *),Bash(git commit *),Bash(git mv *),'
allowed+='Bash(git rm *),Bash(git clone *),Bash(curl *),Bash(tar *),Bash(time *),Bash(timeout *),'
allowed+='Bash(/usr/bin/time *),Bash(taskset *)'

set +e
timeout "${max_hours}h" claude -p "$prompt" \
  --add-dir "$HOME/rattle" \
  --permission-mode acceptEdits \
  --permission-prompts none \
  --allowedTools "$allowed" \
  --output-format stream-json --verbose \
  >"$log.jsonl" 2>"$log.err"
agent_status=$?
set -e
echo "agent exited with $agent_status" >>"$log.runner"
