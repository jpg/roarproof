#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
#
# One-time setup. Run it on your Mac, from the repo folder:
#
#   infra/scripts/first-time-setup.sh
#
# It creates the private GitHub repo, stores the agents' Claude Code token in
# SSM, deploys the dev box, registers the box's deploy key, activates the cost
# tag and launches the first task. It's safe to re-run: finished steps are
# skipped. Uses AWS_PROFILE (default tourelle) and AWS_REGION (default
# ap-southeast-1). Set SKIP_LAUNCH=1 to stop before launching the first task,
# or DEFER_TOKEN=1 to skip the Claude token (and the launch) for now.
# INSTANCE_TYPE and MONTHLY_BUDGET_USD change the stack's parameters.
set -euo pipefail

export AWS_PROFILE="${AWS_PROFILE:-tourelle}"
export AWS_REGION="${AWS_REGION:-ap-southeast-1}"
stack="${STACK:-roarproof-dev}"
repo_name=roarproof
token_param=/roarproof/claude-oauth-token

step() { printf '\n==> %s\n' "$*"; }
need() { command -v "$1" >/dev/null 2>&1 || { echo "Missing $1. $2"; exit 1; }; }

cd "$(dirname "$0")/../.."

step "Checking tools and accounts"
need aws "Install the AWS CLI v2."
need gh "Install it with: brew install gh, then run: gh auth login"
need jq "Install it with: brew install jq"
need claude "Install Claude Code first."
need git ""
account="$(aws sts get-caller-identity --query Account --output text)"
gh auth status >/dev/null 2>&1 || { echo "Run gh auth login first."; exit 1; }
owner="$(gh api user --jq .login)"
full="$owner/$repo_name"
echo "AWS account $account (profile $AWS_PROFILE, region $AWS_REGION), GitHub repo $full"

step "1/6 Private GitHub repo"
chmod +x infra/scripts/*.sh
if [ ! -d .git ]; then
  git init -q -b main
  git add -A
  git commit -q -m "Start roarproof: goals, agent rules, spike task, and the dev box stack"
fi
if gh repo view "$full" >/dev/null 2>&1; then
  echo "$full already exists"
else
  gh repo create "$full" --private \
    --description "Formally verified Roaring bitmaps in Rattle" \
    --source . --remote origin
fi
git remote get-url origin >/dev/null 2>&1 || git remote add origin "https://github.com/$full.git"
git push -q -u origin main
echo "Pushed main to $full"

step "2/6 Claude Code token for the agents"
have_token=1
if aws ssm get-parameter --name "$token_param" --query Parameter.Name --output text >/dev/null 2>&1; then
  echo "Already stored in SSM ($token_param)"
elif [ "${DEFER_TOKEN:-0}" = 1 ]; then
  have_token=0
  echo "Skipped for now (DEFER_TOKEN=1)"
else
  echo "A browser window opens. Approve access, then copy the token that's printed."
  claude setup-token
  printf 'Paste the token here (input is hidden): '
  read -rs token
  echo
  [ -n "$token" ] || { echo "No token entered."; exit 1; }
  TOKEN="$token" jq -n --arg n "$token_param" \
    '{Name: $n, Type: "SecureString", Value: env.TOKEN}' \
    | aws ssm put-parameter --cli-input-json file:///dev/stdin >/dev/null
  unset token
  echo "Stored in SSM as $token_param"
fi

step "3/6 Deploying the dev box ($stack)"
email="${BUDGET_EMAIL:-$(gh api user --jq '.email // empty')}"
[ -n "$email" ] || email="$(git config user.email || true)"
[ -n "$email" ] || { echo "Set BUDGET_EMAIL=you@example.com and re-run."; exit 1; }
echo "Budget alerts go to $email"
overrides=("GitHubRepo=$full" "BudgetEmail=$email")
# INSTANCE_TYPE changes the box's size (it stops and starts; its disk stays),
# and MONTHLY_BUDGET_USD the budget's limit.
[ -n "${INSTANCE_TYPE:-}" ] && overrides+=("InstanceType=$INSTANCE_TYPE")
[ -n "${MONTHLY_BUDGET_USD:-}" ] && overrides+=("MonthlyBudgetUsd=$MONTHLY_BUDGET_USD")
aws cloudformation deploy \
  --template-file infra/template.yaml \
  --stack-name "$stack" \
  --capabilities CAPABILITY_IAM CAPABILITY_AUTO_EXPAND \
  --parameter-overrides "${overrides[@]}" \
  --tags Project=roarproof \
  --no-fail-on-empty-changeset
id="$(aws cloudformation describe-stacks --stack-name "$stack" \
  --query "Stacks[0].Outputs[?OutputKey=='InstanceId'].OutputValue" --output text)"
echo "Instance $id"

run_on_box() {
  local cid status
  cid="$(aws ssm send-command --instance-ids "$id" --document-name AWS-RunShellScript \
    --parameters "$(jq -n --arg c "$1" '{commands: [$c]}')" \
    --query Command.CommandId --output text)"
  while :; do
    sleep 5
    status="$(aws ssm get-command-invocation --command-id "$cid" --instance-id "$id" \
      --query Status --output text 2>/dev/null || echo Pending)"
    case "$status" in
      Success)
        aws ssm get-command-invocation --command-id "$cid" --instance-id "$id" \
          --query StandardOutputContent --output text
        return 0 ;;
      Failed|Cancelled|TimedOut|Cancelling) return 1 ;;
    esac
  done
}

step "4/6 Waiting for the box to finish its first-boot setup (about 10-15 minutes)"
state="$(aws ec2 describe-instances --instance-ids "$id" \
  --query 'Reservations[0].Instances[0].State.Name' --output text)"
if [ "$state" = stopped ]; then
  aws ec2 start-instances --instance-ids "$id" >/dev/null
fi
aws ec2 wait instance-running --instance-ids "$id"
until [ "$(aws ssm describe-instance-information --filters "Key=InstanceIds,Values=$id" \
  --query 'InstanceInformationList[0].PingStatus' --output text)" = Online ]; do
  sleep 10
done
pub=""
for _ in $(seq 1 60); do
  if out="$(run_on_box 'grep -q "^FATAL" /var/log/roarproof-setup.log && { grep "^FATAL" /var/log/roarproof-setup.log; exit 2; }; test -f /var/lib/cloud/instance/boot-finished && cat /home/ec2-user/.ssh/roarproof_deploy.pub')"; then
    pub="$out"
    break
  fi
  printf '.'
  sleep 30
done
echo
[ -n "$pub" ] || {
  echo "Setup didn't finish. Read the log with:"
  echo "  aws ssm start-session --target $id   then   sudo tail -100 /var/log/roarproof-setup.log"
  exit 1
}
echo "Setup finished"

step "5/6 Deploy key for the box"
key_body="$(printf '%s' "$pub" | cut -d' ' -f1,2)"
existing_keys="$(gh api "repos/$full/keys" --jq '.[].key')"
if grep -qF "$key_body" <<<"$existing_keys"; then
  echo "Already registered"
else
  keyfile="$(mktemp)"
  printf '%s\n' "$pub" >"$keyfile"
  gh repo deploy-key add "$keyfile" --repo "$full" --title roarproof-dev --allow-write
  rm -f "$keyfile"
  echo "Registered with write access to $full only"
fi

step "6/6 Cost allocation tag"
if aws ce update-cost-allocation-tags-status --region us-east-1 \
    --cost-allocation-tags-status TagKey=Project,Status=Active >/dev/null 2>&1; then
  echo "Activated Project as a cost allocation tag"
else
  echo "AWS hasn't seen the Project tag yet; it can take up to a day."
  echo "Tomorrow, run: SKIP_LAUNCH=1 infra/scripts/first-time-setup.sh"
  echo "to activate it. Every other step will be skipped."
fi

if [ "$have_token" = 0 ]; then
  echo
  echo "Done, except the Claude token. When you're at this Mac, run:"
  echo "  cd $(pwd) && infra/scripts/first-time-setup.sh"
  echo "It stores the token, skips everything that's finished, and launches task 01."
  exit 0
fi

if [ "${SKIP_LAUNCH:-0}" = 1 ]; then
  echo
  echo "Done. Launch the first task with:"
  echo "  infra/scripts/launch-task.sh docs/tasks/01-dialect-spike.md 6"
  exit 0
fi

step "Launching task 01 (capped at 6 hours)"
bash infra/scripts/launch-task.sh docs/tasks/01-dialect-spike.md 6
