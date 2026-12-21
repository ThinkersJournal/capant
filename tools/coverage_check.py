#!/usr/bin/env python3
"""Capability coverage check (read-only): does the file a capability-graph row cites still exist?

For every provides link whose state is built or partial and that cites a path, the path is tested with
`git cat-file -e <ref>:<path>` at every commit sha named in the row's text and at origin/main of the
repo's checkout. Existence only: it does not test that the row's words about the file are true.

  python tools/coverage_check.py --graph CAPABILITY-GRAPH.json --repos portfolio-repos.json --root C:/Projects

Exit 0: every checked link passes. Exit 1: some link is dead or unchecked (printed as FLAG). Exit 1 too when no link
was checked at all (a graph with no built or partial link).
A path that is not inside a repo (an absolute path) is tested on disk. Also prints the capability ids that have no
built or partial link, which is information, not a failure.
"""
import argparse, json, os, re, subprocess, sys


def git(checkout, *args):
    return subprocess.run(["git", "-C", checkout, *args], capture_output=True, text=True)


def repo_for(pid, repos):
    for r in repos["repos"]:
        if r.get("kind") == "lane" and r.get("lane") == pid:
            return r["repo"]
    for r in repos["repos"]:
        if r["repo"].split("/")[1].lower() == pid.lower():
            return r["repo"]
    return None


def check(graph, repos, root):
    """Return (results, uncovered). A result is (capability, project, state, path, verdict, detail)."""
    results = []
    for p in graph["projects"]:
        for link in p["provides"]:
            cap, state = link[0], link[1]
            if state not in ("built", "partial"):
                continue
            path = link[2] if len(link) > 2 else None
            text = link[3] if len(link) > 3 else ""
            if not path:
                results.append((cap, p["id"], state, path, "FLAG", "no path cited"))
                continue
            if os.path.isabs(path) or re.match(r"^[A-Za-z]:[/\\]", path):
                ok = os.path.exists(path)
                results.append((cap, p["id"], state, path, "ok" if ok else "FLAG", "on disk" if ok else "missing on disk"))
                continue
            repo = repo_for(p["id"], repos)
            checkout = os.path.join(root, repo.split("/")[1]) if repo else None
            if not checkout or not os.path.isdir(checkout):
                results.append((cap, p["id"], state, path, "FLAG", "no checkout"))
                continue
            shas = [s for s in dict.fromkeys(re.findall(r"\b[0-9a-f]{7,40}\b", text))
                    if git(checkout, "cat-file", "-e", s + "^{commit}").returncode == 0]
            refs = shas + ["origin/main"]
            bad = [r for r in refs if git(checkout, "cat-file", "-e", f"{r}:{path}").returncode != 0]
            if bad:
                results.append((cap, p["id"], state, path, "FLAG", "missing at " + " ".join(r[:10] for r in bad)))
            else:
                results.append((cap, p["id"], state, path, "ok", "at " + " ".join(r[:10] for r in refs)))
    have = {r[0] for r in results}
    uncovered = [c for c in dict.fromkeys(c["id"] for c in graph["capabilities"]) if c not in have]
    return results, uncovered


DATE = re.compile(r"\b20\d\d-\d\d-\d\d\b")
SHA = re.compile(r"\b[0-9a-f]{7,40}\b")
NOT_RUN = re.compile(r"(?i)\bnot (built|run|exercised)\b|\btests? not run\b|\bnothing (was )?built\b")


def shape_problems(graph):
    """Rows (project, capability, state, what is missing) of built or partial links whose text names no read date or commit, or does not say whether anything was built or run."""
    out = []
    for p in graph["projects"]:
        for link in p["provides"]:
            if link[1] not in ("built", "partial"):
                continue
            text = link[3] if len(link) > 3 else ""
            missing = []
            if not (DATE.search(text) or SHA.search(text)):
                missing.append("no date or commit")
            if not NOT_RUN.search(text):
                missing.append("no statement of what was built or run")
            if missing:
                out.append((p["id"], link[0], link[1], " and ".join(missing)))
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--graph", required=True)
    ap.add_argument("--repos", required=True)
    ap.add_argument("--root", required=True, help="folder holding each repo's checkout, by repo name")
    ap.add_argument("--shape", action="store_true", help="also list rows whose text lacks a read date or commit, or a built-or-run statement; exit 1 if any")
    a = ap.parse_args(argv)
    with open(a.graph, encoding="utf-8") as f:
        graph = json.load(f)
    with open(a.repos, encoding="utf-8") as f:
        repos = json.load(f)
    results, uncovered = check(graph, repos, a.root)
    for cap, proj, state, path, verdict, detail in results:
        print(f"{verdict:<4} {cap} / {proj} ({state}) {path}: {detail}")
    flags = sum(1 for r in results if r[4] == "FLAG")
    print(f"links {len(results)}, flagged {flags}; capabilities without a built or partial link: {', '.join(uncovered) or 'none'}")
    if not results:
        print("FLAG no built or partial link was checked: an empty population is not a pass")
        return 1
    shape = shape_problems(graph) if a.shape else []
    for proj, cap, state, why in shape:
        print(f"SHAPE {cap} / {proj} ({state}): {why}")
    if a.shape:
        print(f"shape: {len(shape)} of {len(results)} rows lack something")
    return 1 if flags or shape else 0


if __name__ == "__main__":
    sys.exit(main())
