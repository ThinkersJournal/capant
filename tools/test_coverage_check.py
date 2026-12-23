"""Tests for coverage_check.py. Run: python -m unittest discover -s tools (from the repo root)."""
import json, os, subprocess, tempfile, unittest

import coverage_check as cc


def run(cwd, *a):
    subprocess.run(["git", "-C", cwd, *a], check=True, capture_output=True)


class Coverage(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        repo = os.path.join(self.root, "alpha")
        os.makedirs(os.path.join(repo, "src"))
        with open(os.path.join(repo, "src", "lib.rs"), "w") as f:
            f.write("// real file\n")
        run(repo, "init", "-q", "-b", "main")
        run(repo, "-c", "user.name=t", "-c", "user.email=t@t", "add", ".")
        run(repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one")
        # a remote-tracking ref stands in for origin/main
        run(repo, "update-ref", "refs/remotes/origin/main", "HEAD")
        self.sha = subprocess.run(["git", "-C", repo, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
        self.repos = {"repos": [{"repo": "o/alpha", "kind": "lane", "lane": "alpha"}]}

    def tearDown(self):
        self.tmp.cleanup()

    def graph(self, *links):
        return {"capabilities": [{"id": "kv", "name": "n", "needs": []}, {"id": "unused", "name": "u", "needs": []}],
                "projects": [{"id": "alpha", "provides": [list(l) for l in links]}]}

    def test_good_path_passes_at_the_cited_sha_and_main(self):
        g = self.graph(("kv", "built", "src/lib.rs", f"read at {self.sha[:10]}"))
        results, uncovered = cc.check(g, self.repos, self.root)
        self.assertEqual([r[4] for r in results], ["ok"])
        self.assertEqual(uncovered, ["unused"])

    def test_known_bad_dead_path_fails(self):
        g = self.graph(("kv", "built", "src/gone.rs", f"read at {self.sha[:10]}"))
        results, _ = cc.check(g, self.repos, self.root)
        self.assertEqual(results[0][4], "FLAG")
        self.assertIn("missing at", results[0][5])

    def test_main_exit_code_follows_the_flags(self):
        for links, want in (((("kv", "partial", "src/lib.rs", ""),), 0), ((("kv", "partial", "nope.rs", ""),), 1)):
            gp = os.path.join(self.root, "g.json")
            rp = os.path.join(self.root, "r.json")
            json.dump(self.graph(*links), open(gp, "w"))
            json.dump(self.repos, open(rp, "w"))
            self.assertEqual(cc.main(["--graph", gp, "--repos", rp, "--root", self.root]), want)

    def test_planned_rows_are_not_checked_and_missing_checkout_is_flagged(self):
        g = self.graph(("kv", "planned", "src/gone.rs", ""))
        self.assertEqual(cc.check(g, self.repos, self.root)[0], [])
        g = {"capabilities": [], "projects": [{"id": "beta", "provides": [["kv", "built", "x.rs", ""]]}]}
        self.assertEqual(cc.check(g, self.repos, self.root)[0][0][4], "FLAG")


    def files(self, graph_text):
        gp = os.path.join(self.root, "g.json")
        rp = os.path.join(self.root, "r.json")
        with open(gp, "w", encoding="utf-8", newline="") as f:
            f.write(graph_text)
        json.dump(self.repos, open(rp, "w"))
        return ["--graph", gp, "--repos", rp, "--root", self.root]

    def test_zero_link_graph_is_not_a_pass(self):
        # known bad first: a graph with no built or partial link checked nothing, so exit 0 would read as good news
        args = self.files(json.dumps({"capabilities": [], "projects": []}))
        self.assertNotEqual(cc.main(args), 0)

    def test_only_planned_links_is_not_a_pass(self):
        args = self.files(json.dumps(self.graph(("kv", "planned", "src/lib.rs", ""))))
        self.assertNotEqual(cc.main(args), 0)

    def test_link_without_a_path_is_flagged(self):
        results, _ = cc.check(self.graph(("kv", "built")), self.repos, self.root)
        self.assertEqual((results[0][4], results[0][5]), ("FLAG", "no path cited"))

    def test_duplicate_link_ids_are_each_checked(self):
        g = self.graph(("kv", "built", "src/lib.rs", ""), ("kv", "built", "src/gone.rs", ""))
        results, _ = cc.check(g, self.repos, self.root)
        self.assertEqual([r[4] for r in results], ["ok", "FLAG"])

    def test_duplicate_capability_id_is_listed_once_when_uncovered(self):
        g = self.graph()
        g["capabilities"].append({"id": "unused", "name": "again", "needs": []})
        self.assertEqual(cc.check(g, self.repos, self.root)[1].count("unused"), 1)

    def test_crlf_graph_file_reads_the_same(self):
        text = json.dumps(self.graph(("kv", "built", "src/lib.rs", "")), indent=2).replace("\n", "\r\n")
        self.assertEqual(cc.main(self.files(text)), 0)

    def test_path_with_a_stray_carriage_return_is_flagged_not_passed(self):
        g = self.graph(("kv", "built", "src/lib.rs\r", ""))
        self.assertEqual(cc.check(g, self.repos, self.root)[0][0][4], "FLAG")

    def test_absolute_path_is_tested_on_disk(self):
        real = os.path.join(self.root, "alpha", "src", "lib.rs")
        g = self.graph(("kv", "built", real, ""), ("kv", "built", real + ".no", ""))
        self.assertEqual([r[4] for r in cc.check(g, self.repos, self.root)[0]], ["ok", "FLAG"])


    def test_file_missing_at_the_cited_sha_but_present_at_main_is_flagged(self):
        # known bad: the cited commit predates the file, main has it; the row's own ref is the one that must hold
        repo = os.path.join(self.root, "alpha")
        run(repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "base")
        old = subprocess.run(["git", "-C", repo, "rev-parse", "HEAD~1"], capture_output=True, text=True).stdout.strip()
        with open(os.path.join(repo, "src", "later.rs"), "w") as f:
            f.write("// later\n")
        run(repo, "-c", "user.name=t", "-c", "user.email=t@t", "add", ".")
        run(repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "later")
        run(repo, "update-ref", "refs/remotes/origin/main", "HEAD")
        g = self.graph(("kv", "built", "src/later.rs", f"read at {old[:10]}"))
        results, _ = cc.check(g, self.repos, self.root)
        self.assertEqual(results[0][4], "FLAG")
        self.assertIn(old[:10], results[0][5])


    def test_listed_repo_with_no_checkout_folder_is_flagged(self):
        repos = {"repos": [{"repo": "o/beta", "kind": "lane", "lane": "beta"}]}
        g = {"capabilities": [], "projects": [{"id": "beta", "provides": [["kv", "built", "x.rs", ""]]}]}
        r = cc.check(g, repos, self.root)[0][0]
        self.assertEqual((r[4], r[5]), ("FLAG", "no checkout"))


    def test_shape_known_bad_rows_are_listed_with_the_reason(self):
        g = self.graph(
            ("kv", "built", "src/lib.rs", "read 2026-12-01 at abcdef1. Not built or run by CapAnt"),
            ("kv", "built", "src/lib.rs", "capant read 2026-11-01 at abcdef1: files exist"),
            ("kv", "partial", "src/lib.rs", "files exist. Not built or run"),
            ("kv", "planned", "src/lib.rs", "nothing"),
        )
        self.assertEqual([r[3] for r in cc.shape_problems(g)],
                         ["no statement of what was built or run", "no date or commit"])

    def test_shape_accepts_the_usual_wordings(self):
        for words in ("tests not run by capant", "Tests not run", "nothing built", "Not built or run by CapAnt", "not exercised"):
            g = self.graph(("kv", "built", "src/lib.rs", f"2026-12-01. {words}"))
            self.assertEqual(cc.shape_problems(g), [], words)

    def test_shape_flag_changes_the_exit_code_only_when_asked(self):
        rp = os.path.join(self.root, "r.json")
        gp = os.path.join(self.root, "g.json")
        json.dump(self.repos, open(rp, "w"))
        json.dump(self.graph(("kv", "built", "src/lib.rs", "read 2026-12-01 at abcdef1, files only")), open(gp, "w"))
        base = ["--graph", gp, "--repos", rp, "--root", self.root]
        self.assertEqual(cc.main(base), 0)
        self.assertEqual(cc.main(base + ["--shape"]), 1)


if __name__ == "__main__":
    unittest.main()
