#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Run this on your Mac. Starts the dev box if it is stopped, then starts one
# agent task on it through SSM and returns. The box stops itself once its last
# run has finished.
#
#   infra/scripts/launch-task.sh docs/tasks/01-dialect-spike.md [max-hours]
#
# Launch again for each task to run several at once, up to MAX_RUNS on the box
# (default: one per 4 vCPUs). Tasks that run side by side must not edit the
# same files. EXCLUSIVE=1 gives a task the box to itself, for timings.
#
# Needs the AWS CLI and jq, with credentials for the account and region of the
# roarproof-dev stack (override with STACK=... and AWS_REGION=...).
set -euo pipefail

task="${1:?usage: launch-task.sh docs/tasks/<file>.md [max-hours]}"
max_hours="${2:-6}"
stack="${STACK:-roarproof-dev}"
exclusive="${EXCLUSIVE:-0}"
max_runs="${MAX_RUNS:-}"

cd "$(dirname "$0")/../.."
case "$max_hours" in '' | *[!0-9]*) echo "max-hours must be a whole number"; exit 1 ;; esac
case "$task" in docs/tasks/*.md) ;; *) echo "The task must be docs/tasks/<file>.md"; exit 1 ;; esac
case "$max_runs" in *[!0-9]*) echo "MAX_RUNS must be a whole number"; exit 1 ;; esac
git fetch -q origin main
git cat-file -e "origin/main:$task" 2>/dev/null || { echo "$task is not on origin/main: push it first."; exit 1; }

# On the box, as ec2-user: a fresh checkout of main for this run, with Rattle
# beside it, and the runner started from it in the background.
remote="$(cat <<EOF
set -euo pipefail
mkdir -p ~/runs ~/agent-logs
dir=~/runs/\$(date -u +%Y%m%dT%H%M%SZ)-\$\$
mkdir "\$dir"
git clone -q "git@github.com:\$(cat ~/.roarproof-repo).git" "\$dir/roarproof"
ln -s ~/rattle "\$dir/rattle"
cd "\$dir/roarproof"
EXCLUSIVE=$exclusive ${max_runs:+MAX_RUNS=$max_runs} setsid nohup infra/scripts/run-agent.sh $(printf '%q %q' "$task" "$max_hours") \
  >>~/agent-logs/launch.log 2>&1 </dev/null &
echo "\$dir"
EOF
)"
cmd="runuser -l ec2-user -c $(printf '%q' "$remote")"
if [ "${DRY_RUN:-0}" = 1 ]; then printf '%s\n' "$cmd"; exit 0; fi

id="$(aws cloudformation describe-stacks --stack-name "$stack" \
  --query "Stacks[0].Outputs[?OutputKey=='InstanceId'].OutputValue" --output text)"

echo "Starting $id"
aws ec2 start-instances --instance-ids "$id" >/dev/null
aws ec2 wait instance-running --instance-ids "$id"

echo "Waiting for SSM"
until [ "$(aws ssm describe-instance-information \
  --filters "Key=InstanceIds,Values=$id" \
  --query 'InstanceInformationList[0].PingStatus' --output text)" = Online ]; do
  sleep 10
done


command_id="$(aws ssm send-command --instance-ids "$id" \
  --document-name AWS-RunShellScript \
  --comment "roarproof: $task" \
  --parameters "$(jq -n --arg c "$cmd" '{commands: [$c]}')" \
  --query Command.CommandId --output text)"

status=Pending
while [ "$status" = Pending ] || [ "$status" = InProgress ] || [ "$status" = Delayed ]; do
  sleep 3
  status="$(aws ssm get-command-invocation --command-id "$command_id" --instance-id "$id" \
    --query Status --output text 2>/dev/null || echo Pending)"
done
if [ "$status" != Success ]; then
  echo "Starting $task failed ($status):"
  aws ssm get-command-invocation --command-id "$command_id" --instance-id "$id" \
    --query StandardErrorContent --output text
  exit 1
fi
run_dir="$(aws ssm get-command-invocation --command-id "$command_id" --instance-id "$id" \
  --query StandardOutputContent --output text | grep . | tail -1)"
echo "Started $task on $id, in $run_dir."
echo "If the box already has its limit of runs, the runner refuses it: see infra/scripts/runs.sh."
echo "The agent's branch appears on GitHub as agent/$(basename "$task" .md)-<time> when it finishes."
