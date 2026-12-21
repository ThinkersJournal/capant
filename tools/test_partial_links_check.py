"""Tests for partial_links_check.py. Run: python -m unittest discover -s tools (from the repo root)."""
import json, os, tempfile, unittest

import partial_links_check as pl

PAGE = """# t

| Project | Capability | File named | Missing |
|---|---|---|---|
| alpha | kv | `src/a.rs` | x |
| beta | rank | `src/b.rs` | y |

after the table
| Project | Capability | other | x |
|---|---|---|---|
| gamma | zzz | `no.rs` | not read |
"""


def graph(*links):
    projects = {}
    for p, c, f, s in links:
        projects.setdefault(p, []).append([c, s, f, "t"])
    return {"projects": [{"id": p, "provides": v} for p, v in projects.items()]}


class Check(unittest.TestCase):
    def kinds(self, g, page=PAGE):
        return [(k, p) for k, p, c, d in pl.compare(pl.page_rows(page), pl.graph_partials(g))]

    def test_matching_page_has_no_problem(self):
        g = graph(("alpha", "kv", "src/a.rs", "partial"), ("beta", "rank", "src/b.rs", "partial"), ("beta", "x", "z", "built"))
        self.assertEqual(self.kinds(g), [])

    def test_known_bad_partial_link_missing_from_the_page(self):
        g = graph(("alpha", "kv", "src/a.rs", "partial"), ("beta", "rank", "src/b.rs", "partial"), ("delta", "q", "src/q.rs", "partial"))
        self.assertEqual(self.kinds(g), [("MISSING", "delta")])

    def test_known_bad_page_row_for_a_link_that_is_no_longer_partial(self):
        g = graph(("alpha", "kv", "src/a.rs", "partial"), ("beta", "rank", "src/b.rs", "built"))
        self.assertEqual(self.kinds(g), [("EXTRA", "beta")])

    def test_known_bad_wrong_file(self):
        g = graph(("alpha", "kv", "src/other.rs", "partial"), ("beta", "rank", "src/b.rs", "partial"))
        self.assertEqual(self.kinds(g), [("WRONG-FILE", "alpha")])

    def test_only_the_first_table_is_read(self):
        self.assertEqual([r[0] for r in pl.page_rows(PAGE)], ["alpha", "beta"])

    def test_duplicate_page_row_is_reported(self):
        page = PAGE.replace("| beta | rank | `src/b.rs` | y |", "| alpha | kv | `src/a.rs` | x |")
        g = graph(("alpha", "kv", "src/a.rs", "partial"))
        self.assertIn("DUPLICATE", [k for k, *_ in pl.compare(pl.page_rows(page), pl.graph_partials(g))])

    def test_empty_page_or_graph_is_not_a_pass(self):
        d = tempfile.mkdtemp()
        gp, pp = os.path.join(d, "g.json"), os.path.join(d, "p.md")
        json.dump(graph(("alpha", "kv", "src/a.rs", "built")), open(gp, "w"))
        open(pp, "w").write("# no table\n")
        self.assertEqual(pl.main(["--graph", gp, "--page", pp]), 1)

    def test_crlf_page(self):
        self.assertEqual(len(pl.page_rows(PAGE.replace("\n", "\r\n"))), 2)


    def test_an_earlier_table_with_another_header_is_skipped(self):
        page = "| Project | Notes |\n|---|---|\n| zeta | `no.rs` |\n\n" + PAGE
        self.assertEqual([r[0] for r in pl.page_rows(page)], ["alpha", "beta"])

    def test_planned_and_claimed_links_are_not_partial(self):
        g = graph(("a", "x", "f", "planned"), ("b", "y", "g", "claimed"), ("c", "z", "h", "partial"))
        self.assertEqual(pl.graph_partials(g), [("c", "z", "h")])

    def test_main_exit_codes(self):
        d = tempfile.mkdtemp()
        gp, pp = os.path.join(d, "g.json"), os.path.join(d, "p.md")
        open(pp, "w").write(PAGE)
        json.dump(graph(("alpha", "kv", "src/a.rs", "partial"), ("beta", "rank", "src/b.rs", "partial")), open(gp, "w"))
        self.assertEqual(pl.main(["--graph", gp, "--page", pp]), 0)
        json.dump(graph(("alpha", "kv", "src/a.rs", "partial")), open(gp, "w"))
        self.assertEqual(pl.main(["--graph", gp, "--page", pp]), 1)


if __name__ == "__main__":
    unittest.main()
