#!/usr/bin/env python3
"""Moved-ref report (read-only): which capability-graph rows have moved under the commit they name?

For each built or partial link whose text names a commit that exists in the project's checkout, count the commits
from the LAST such commit named in the text (the order the row's author wrote them; a re-read note appended to a row moves its ref) to origin/main, to the cited file and overall:

  python tools/moved_refs.py --graph CAPABILITY-GRAPH.json --repos portfolio-repos.json --root C:/Projects

A non-zero count for the cited file means the file changed since the row was read: re-read the row (the words check).
A zero means only that the file did not change; it does not say the row's sentences are true. Run `git fetch` in each
checkout first, or the counts are against a stale origin/main. Exit 1 if no row could be checked at all.
"""
import argparse, json, os, re, sys

from coverage_check import git, repo_for


def moved(graph, repos, root):
    """Return (rows, skipped). A row is (project, capability, state, sha, path_count, all_count); skipped is (project, capability, why)."""
    rows, skipped = [], []
    for p in graph["projects"]:
        for link in p["provides"]:
            cap, state = link[0], link[1]
            if state not in ("built", "partial"):
                continue
            path = link[2] if len(link) > 2 else ""
            text = link[3] if len(link) > 3 else ""
            if not path or os.path.isabs(path) or re.match(r"^[A-Za-z]:[/\\]", path):
                skipped.append((p["id"], cap, "path is not inside a repo"))
                continue
            repo = repo_for(p["id"], repos)
            checkout = os.path.join(root, repo.split("/")[1]) if repo else None
            if not checkout or not os.path.isdir(checkout):
                skipped.append((p["id"], cap, "no checkout"))
                continue
            shas = [s for s in dict.fromkeys(re.findall(r"\b[0-9a-f]{7,40}\b", text))
                    if git(checkout, "cat-file", "-e", s + "^{commit}").returncode == 0]
            if not shas:
                skipped.append((p["id"], cap, "no commit named"))
                continue
            sha = shas[-1]
            n_path = git(checkout, "rev-list", "--count", f"{sha}..origin/main", "--", path).stdout.strip()
            n_all = git(checkout, "rev-list", "--count", f"{sha}..origin/main").stdout.strip()
            if not n_path.isdigit() or not n_all.isdigit():
                skipped.append((p["id"], cap, f"git could not count from {sha[:9]}"))
                continue
            rows.append((p["id"], cap, state, sha, int(n_path), int(n_all)))
    return rows, skipped


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--graph", required=True)
    ap.add_argument("--repos", required=True)
    ap.add_argument("--root", required=True)
    a = ap.parse_args(argv)
    with open(a.graph, encoding="utf-8") as f:
        graph = json.load(f)
    with open(a.repos, encoding="utf-8") as f:
        repos = json.load(f)
    rows, skipped = moved(graph, repos, a.root)
    for proj, cap, state, sha, n_path, n_all in sorted(rows, key=lambda r: (-r[4], r[0], r[1])):
        flag = "MOVED" if n_path else "same "
        print(f"{flag} {proj} / {cap} ({state}) {sha[:9]}: file {n_path}, all {n_all}")
    for proj, cap, why in skipped:
        print(f"skip  {proj} / {cap}: {why}")
    print(f"rows {len(rows)}, moved {sum(1 for r in rows if r[4])}, skipped {len(skipped)}")
    return 0 if rows else 1


if __name__ == "__main__":
    sys.exit(main())
