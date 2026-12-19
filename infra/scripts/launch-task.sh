#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Run this on your Mac. Starts the dev box if it is stopped, then starts one
# agent task on it through SSM and returns. The box stops itself afterwards.
#
#   infra/scripts/launch-task.sh docs/tasks/01-dialect-spike.md [max-hours]
#
# Needs the AWS CLI and jq, with credentials for the account and region of the
# roarproof-dev stack (override with STACK=... and AWS_REGION=...).
set -euo pipefail

task="${1:?usage: launch-task.sh docs/tasks/<file>.md [max-hours]}"
max_hours="${2:-6}"
stack="${STACK:-roarproof-dev}"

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

cmd="runuser -l ec2-user -c 'test -d ~/roarproof || git clone -q git@github.com:\$(cat ~/.roarproof-repo).git ~/roarproof; cd ~/roarproof && git fetch -q origin && git checkout -q -f --detach origin/main && \
setsid nohup infra/scripts/run-agent.sh $task $max_hours >>~/agent-logs/launch.log 2>&1 </dev/null &'"

command_id="$(aws ssm send-command --instance-ids "$id" \
  --document-name AWS-RunShellScript \
  --comment "roarproof: $task" \
  --parameters "$(jq -n --arg c "$cmd" '{commands: [$c]}')" \
  --query Command.CommandId --output text)"

echo "Started $task on $id (SSM command $command_id)."
echo "The agent's branch appears on GitHub as agent/$(basename "$task" .md)-<time> when it finishes."
