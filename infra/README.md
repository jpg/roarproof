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

The second argument caps the run in hours (default 6). The task file has to be
on `origin/main`. When the agent finishes or hits the cap, the runner pushes
`agent/<task>-<time>` to GitHub. On the box, `~/agent-logs/` keeps each run's
full transcript (`.jsonl`), errors (`.err`) and runner notes (`.runner`).

### Several runs at once

Launch again to run another task beside the first. Each run gets its own
checkout of `main` in `~/runs/`, with `~/rattle` linked beside it as
`../rattle`, and its own Bazel output base. All runs share one Bazel disk cache.

- **How many:** up to `MAX_RUNS` (default: one per 4 vCPUs, so 2 on
  `m7i.2xlarge` and 8 on `m7i.8xlarge`). A run past the limit is refused, and
  the refusal is in `~/agent-logs/launch.log`.
- **Their share:** each run's Bazel gets an equal share of the CPUs and of 80%
  of the memory, through the checkout's `user.bazelrc`: about 12.6 GB on either
  size with the default `MAX_RUNS`. That holds a full proof of Rattle's
  libraries (`--define checked=off`), which needs about 9 GB.
- **Timings:** `EXCLUSIVE=1 infra/scripts/launch-task.sh …` refuses to start
  beside other runs, and others refuse to start beside it.
- **Which tasks:** runs side by side must not edit the same files, since each
  pushes its own branch and someone merges them afterwards.
- **What's running:** `infra/scripts/runs.sh` lists the active runs, how long
  each has run and how long its transcript is. It doesn't start the box.
- **After a run:** once its branch is pushed, the runner frees its output base
  and deletes its checkout. If the push fails, the checkout stays in `~/runs/`.

To give the box more room, resize it: it stops and starts, and its disk stays.

```sh
INSTANCE_TYPE=m7i.8xlarge MONTHLY_BUDGET_USD=300 SKIP_LAUNCH=1 infra/scripts/first-time-setup.sh
```

`m7i.8xlarge` (32 vCPUs, 128 GiB) is about US$2 an hour on demand in Singapore,
four times the default.

## What stops the box

- The runner, one minute after the last active run ends. A run that starts in
  that minute cancels the shutdown.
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
