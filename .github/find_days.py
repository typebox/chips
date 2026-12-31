#!/usr/bin/env python3
"""Runs the cases of each day one time, and gives the pipeline a job for each day with its result.

A player did not solve the later days yet, and that is no error. So the list goes up to the last day
that passes now, or that had a job in the pipeline of an earlier commit of the same history. So a day
that somebody solved and then broke stays in the list, and its job fails. Day 0 is always in the list.
In the repository chips, which has the folder `play`, each day must pass.

It writes `days`, a list such as [0,1,2], and `wrong`, which has the lines of each day that fails.
"""
import json
import os
import re
import subprocess
import sys

LINES = 40  # of each day that fails


def cases(day):
    """The lines that say what is wrong with a day, or nothing when its cases pass."""
    env = {k: v for k, v in os.environ.items() if k != "GH_TOKEN"} | {"CHIPS_DAY": str(day)}
    run = subprocess.run(
        ["cargo", "test", "-q", "-p", "chips", "--test", "days"], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if run.returncode == 0:
        return ""
    text = run.stdout.decode("utf-8", "replace")
    lines = [x for x in text.splitlines() if re.match(r"\d+-.*cases[/\\]|error", x)]
    more = [f"... and {len(lines) - LINES} more lines"] if len(lines) > LINES else []
    return "\n".join([x[:300] for x in lines[:LINES]] + more) or text[-3000:] or "The cases did not pass."


def github(path):
    run = subprocess.run(["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/{path}"], capture_output=True)
    if run.returncode:
        raise OSError(run.stderr.decode("utf-8", "replace").strip())
    return json.loads(run.stdout)


def days_before():
    """The days that had a job in the newest pipeline of an earlier commit. A branch that starts again
    from the first commit has no such pipeline, so nothing counts there."""
    commits = subprocess.run(["git", "rev-list", "HEAD"], capture_output=True, text=True, check=True).stdout.split()
    runs = github("actions/workflows/days.yml/runs?status=completed&per_page=100")["workflow_runs"]
    age = {commit: i for i, commit in enumerate(commits)}
    for run in sorted((r for r in runs if r["head_sha"] in age), key=lambda r: age[r["head_sha"]]):
        jobs = github(f"actions/runs/{run['id']}/jobs?per_page=100")["jobs"]
        found = [int(m[1]) for m in (re.fullmatch(r"Day (\d+)", j["name"]) for j in jobs) if m]
        if found:
            return found
    return []


def main():
    every = sorted(int(d.split("-")[0]) for d in os.listdir("days") if re.match(r"\d+-", d))
    wrong = {day: lines for day in every if (lines := cases(day))}
    passed = [day for day in every if day not in wrong]
    notes, before = [], []
    if os.path.isdir("play"):
        last = every[-1]
    else:
        try:
            before = days_before()
        except (OSError, KeyError, ValueError, subprocess.CalledProcessError) as e:
            notes.append("**GitHub did not show the earlier pipelines.** So a last day that you solved "
                         f"before and that fails now has no job here. `{str(e)[:200]}`")
            print(f"::warning::GitHub did not show the earlier pipelines: {str(e)[:200]!r}")
        last = max([0, *passed, *(d for d in before if d in every)])
    days = [day for day in every if day <= last]
    broken = [day for day in days if day in wrong]
    if broken:
        notes.append(f"**These days fail:** {', '.join(map(str, broken))}. A later day passes, or the day had a "
                     "job before. Look at your last change, and at new cases that came with an update.")
    following = [day for day in every if day > last]
    if following:
        notes.append(f"**Day {following[0]} is next.** The cases of that day that fail now:"
                     f"\n\n```text\n{wrong[following[0]]}\n```")
    elif not broken:
        notes.append("All days pass.")
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as f:
        # JSON keeps each line end inside one line, so no output can start a second one.
        print(f"days={json.dumps(days)}", file=f)
        print(f"wrong={json.dumps({str(day): wrong[day] for day in broken})}", file=f)
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as f:
        print("\n\n".join(notes), file=f)


if __name__ == "__main__":
    sys.exit(main())
