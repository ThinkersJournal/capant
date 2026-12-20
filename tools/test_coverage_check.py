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


if __name__ == "__main__":
    unittest.main()
