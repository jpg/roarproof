#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# Run this on your Mac. Says whether the dev box is up, and if it is, which agent
# runs are active on it, how long each has run, and how far its transcript has got.
# It doesn't start the box.
#
#   infra/scripts/runs.sh
set -euo pipefail

stack="${STACK:-roarproof-dev}"
id="$(aws cloudformation describe-stacks --stack-name "$stack" \
  --query "Stacks[0].Outputs[?OutputKey=='InstanceId'].OutputValue" --output text)"
state="$(aws ec2 describe-instances --instance-ids "$id" \
  --query 'Reservations[0].Instances[0].State.Name' --output text)"
echo "$id is $state"
[ "$state" = running ] || exit 0

remote="$(cat <<'EOF'
cd ~/agent-logs 2>/dev/null || { echo "no runs yet"; exit 0; }
now=$(date +%s)
found=0
for slot in /tmp/roarproof-runs/*; do
  [ -e "$slot" ] || continue
  found=1
  run=${slot##*/}; run=${run#EXCLUSIVE-}
  started=$(stat -c %Y "$slot")
  lines=$(wc -l < "$run.jsonl" 2>/dev/null || echo 0)
  kind=""
  if [ "${slot#*/EXCLUSIVE-}" != "$slot" ]; then kind=" (exclusive)"; fi
  echo "$run$kind: $(( (now - started) / 60 )) min, $lines transcript lines"
done
[ "$found" = 1 ] || echo "no active runs"
echo "last launches and refusals:"
tail -n 3 launch.log 2>/dev/null | sed 's/^/  /'
EOF
)"
cmd="runuser -l ec2-user -c $(printf '%q' "$remote")"
command_id="$(aws ssm send-command --instance-ids "$id" --document-name AWS-RunShellScript \
  --parameters "$(jq -n --arg c "$cmd" '{commands: [$c]}')" --query Command.CommandId --output text)"
status=Pending
while [ "$status" = Pending ] || [ "$status" = InProgress ] || [ "$status" = Delayed ]; do
  sleep 2
  status="$(aws ssm get-command-invocation --command-id "$command_id" --instance-id "$id" \
    --query Status --output text 2>/dev/null || echo Pending)"
done
aws ssm get-command-invocation --command-id "$command_id" --instance-id "$id" \
  --query StandardOutputContent --output text
