#!/usr/bin/env python3
"""Partial-links page check (read-only): does docs/PARTIAL-LINKS.md list exactly the graph's partial links?

  python tools/partial_links_check.py --graph CAPABILITY-GRAPH.json --page docs/PARTIAL-LINKS.md

The first table of the page has one row per partial link: project, capability, `file named`, what is missing.
Compared as (project, capability, file) sets against every link in the graph whose state is `partial`.
Prints MISSING (in the graph, not on the page), EXTRA (on the page, not partial in the graph) and WRONG-FILE
(same project and capability, a different file). Exit 1 on any of them. It does not check the missing-piece text.
"""
import argparse, json, re, sys


def page_rows(text):
    """The (project, capability, file) triples of the first markdown table that has a Project column."""
    rows, started = [], False
    for line in text.replace("\r\n", "\n").split("\n"):
        if not started:
            started = line.startswith("| Project | Capability |")
            continue
        if not line.startswith("|"):
            break
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if cells and set(cells[0]) <= set("-: "):
            continue
        m = re.match(r"^`([^`]+)`$", cells[2]) if len(cells) > 2 else None
        rows.append((cells[0], cells[1], m.group(1) if m else cells[2] if len(cells) > 2 else ""))
    return rows


def graph_partials(graph):
    return [(p["id"], l[0], l[2] if len(l) > 2 else "") for p in graph["projects"] for l in p["provides"] if l[1] == "partial"]


def compare(page, partials):
    """Return a list of (kind, project, capability, detail)."""
    out = []
    page_keys = {(p, c): f for p, c, f in page}
    graph_keys = {(p, c): f for p, c, f in partials}
    for k, f in graph_keys.items():
        if k not in page_keys:
            out.append(("MISSING", k[0], k[1], f))
        elif page_keys[k] != f:
            out.append(("WRONG-FILE", k[0], k[1], f"page {page_keys[k]} graph {f}"))
    for k, f in page_keys.items():
        if k not in graph_keys:
            out.append(("EXTRA", k[0], k[1], f))
    if len(page) != len(page_keys):
        out.append(("DUPLICATE", "-", "-", f"{len(page) - len(page_keys)} repeated project and capability pair(s) on the page"))
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--graph", required=True)
    ap.add_argument("--page", required=True)
    a = ap.parse_args(argv)
    with open(a.graph, encoding="utf-8") as f:
        graph = json.load(f)
    with open(a.page, encoding="utf-8") as f:
        page = page_rows(f.read())
    partials = graph_partials(graph)
    problems = compare(page, partials)
    for kind, proj, cap, detail in problems:
        print(f"{kind} {proj} / {cap}: {detail}")
    print(f"page rows {len(page)}, partial links in the graph {len(partials)}, problems {len(problems)}")
    if not page or not partials:
        print("FLAG an empty side is not a pass")
        return 1
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
