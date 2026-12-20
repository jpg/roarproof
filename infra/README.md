# The dev box

One EC2 instance where agents build and prove roarproof. It has no inbound
ports (you reach it through SSM), pulls its secrets from SSM Parameter Store,
and stops itself when no agent is running. You start runs from your Mac with
`launch-task.sh`; each run pushes a branch to GitHub and then stops the box.

Default size is `m7i.2xlarge` (8 vCPUs, 32 GiB), about US$0.50 an hour on
demand in Singapore. A stopped box costs only its 100 GB disk, roughly $10 a
month.

## One-time setup

On your Mac, from the repo folder, run:

```sh
infra/scripts/first-time-setup.sh
```

You need the AWS CLI, `gh` (signed in), `jq` and Claude Code. The script uses
the `tourelle` AWS profile and `ap-southeast-1` unless you set `AWS_PROFILE` or
`AWS_REGION`, and it skips any step that is already done. It:

1. creates the private `roarproof` repo on your GitHub account and pushes `main`
2. runs `claude setup-token`, which needs your approval in the browser, and
   stores the token in SSM Parameter Store as a SecureString. Agent runs draw on
   your Claude plan's usage; nothing uses Bedrock or an API key.
3. deploys this stack with `aws cloudformation deploy`, sending budget alerts to
   your GitHub email (set `BUDGET_EMAIL` to change it)
4. waits for the box's first-boot setup, about 10–15 minutes
5. registers the box's deploy key on the repo. The box generates the key
   itself, so the private half never leaves it, and the key works on this repo
   only.
6. activates `Project` as a cost allocation tag. AWS can take up to a day to see
   the tag; until then this step fails harmlessly, so run
   `SKIP_LAUNCH=1 infra/scripts/first-time-setup.sh` again the next day.

Then it launches task 01. To watch the box's setup log yourself (this needs the
Session Manager plugin):

```sh
aws ssm start-session --target <instance-id>
sudo tail -f /var/log/roarproof-setup.log
```

## Running a task

```sh
infra/scripts/launch-task.sh docs/tasks/01-dialect-spike.md 6
```

The second argument caps the run in hours (default 6). When the agent finishes
or hits the cap, the runner pushes `agent/<task>-<time>` to GitHub and stops the
instance. On the box, `~/agent-logs/` keeps each run's full transcript
(`.jsonl`), errors (`.err`) and runner notes (`.runner`).

## What stops the box

- The runner, one minute after each run ends.
- An on-box check every 10 minutes. It stops the box when no run and no SSM
  session has been active for two checks in a row (after a 20-minute grace
  period at boot).
- A CloudWatch backstop, after three hours of near-zero CPU.

## Trust

`InstallRattleup=true` (the default) installs the unofficial prebuilt compiler
from `mikamika06/rattleup`, pinned to `rattle-3237c1496`, and first boot fails
unless `bin/rattle` has this SHA-256:

```text
f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0
```

Independent bootstraps of upstream commit `3237c1496`, on different machines,
report that same hash in
[anthropics/rattle#13](https://github.com/anthropics/rattle/issues/13), so the
binary is upstream's compiler. We don't bootstrap it ourselves: we publish the
hash, and anyone who wants to check it builds Rattle from source at that commit
and compares the hash of `rattle/build/rattle`.

The archive also holds recorded proof results for Rattle's own libraries,
which nobody has reported reproducing. `rattle-bazel-setup` makes builds reuse
them (`--define checked=take`), which is fine while working. A verdict that we
publish doesn't: it proves the libraries again, with the hash-checked
compiler, from upstream's source in `../rattle`.

```sh
bazel build --define checked=off //...
```

That took about 6 minutes on this box in task 01b. What remains trusted is
what upstream's
[threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
lists, and our spec in `specs/`.
