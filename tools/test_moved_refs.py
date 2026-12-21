"""Tests for moved_refs.py. Run: python -m unittest discover -s tools (from the repo root)."""
import json, os, subprocess, tempfile, unittest

import moved_refs as mr


def run(cwd, *a):
    subprocess.run(["git", "-C", cwd, "-c", "user.name=t", "-c", "user.email=t@t", *a], check=True, capture_output=True)


class Moved(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = self.tmp.name
        self.repo = os.path.join(self.root, "alpha")
        os.makedirs(os.path.join(self.repo, "src"))
        self.write("src/a.rs", "one\n")
        self.write("src/b.rs", "one\n")
        run(self.repo, "init", "-q", "-b", "main")
        run(self.repo, "add", ".")
        run(self.repo, "commit", "-qm", "one")
        self.sha = subprocess.run(["git", "-C", self.repo, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
        self.repos = {"repos": [{"repo": "o/alpha", "kind": "lane", "lane": "alpha"}]}

    def tearDown(self):
        self.tmp.cleanup()

    def write(self, rel, text):
        with open(os.path.join(self.repo, rel), "w") as f:
            f.write(text)

    def commit_change(self, rel):
        self.write(rel, "two\n")
        run(self.repo, "add", ".")
        run(self.repo, "commit", "-qm", "change " + rel)
        run(self.repo, "update-ref", "refs/remotes/origin/main", "HEAD")

    def graph(self, *links):
        return {"capabilities": [], "projects": [{"id": "alpha", "provides": [list(l) for l in links]}]}

    def test_known_bad_changed_file_is_moved(self):
        run(self.repo, "update-ref", "refs/remotes/origin/main", "HEAD")
        self.commit_change("src/a.rs")
        rows, _ = mr.moved(self.graph(("kv", "built", "src/a.rs", f"read at {self.sha[:10]}")), self.repos, self.root)
        self.assertEqual((rows[0][4], rows[0][5]), (1, 1))

    def test_other_file_changed_is_not_moved_but_counts_in_all(self):
        run(self.repo, "update-ref", "refs/remotes/origin/main", "HEAD")
        self.commit_change("src/b.rs")
        rows, _ = mr.moved(self.graph(("kv", "built", "src/a.rs", f"read at {self.sha[:10]}")), self.repos, self.root)
        self.assertEqual((rows[0][4], rows[0][5]), (0, 1))

    def test_unchanged_is_zero_and_zero(self):
        run(self.repo, "update-ref", "refs/remotes/origin/main", "HEAD")
        rows, _ = mr.moved(self.graph(("kv", "partial", "src/a.rs", f"at {self.sha[:10]}")), self.repos, self.root)
        self.assertEqual((rows[0][4], rows[0][5]), (0, 0))

    def test_skips_say_why(self):
        run(self.repo, "update-ref", "refs/remotes/origin/main", "HEAD")
        g = self.graph(("kv", "built", "src/a.rs", "no commit here"), ("kv", "built", "C:/x/y.sh", "abc1234"), ("kv", "planned", "src/a.rs", ""))
        rows, skipped = mr.moved(g, self.repos, self.root)
        self.assertEqual(rows, [])
        self.assertEqual([s[2] for s in skipped], ["no commit named", "path is not inside a repo"])

    def test_missing_checkout_is_skipped_and_exit_is_one_when_nothing_checked(self):
        g = {"capabilities": [], "projects": [{"id": "beta", "provides": [["kv", "built", "x.rs", "abc1234"]]}]}
        gp, rp = os.path.join(self.root, "g.json"), os.path.join(self.root, "r.json")
        json.dump(g, open(gp, "w"))
        json.dump({"repos": [{"repo": "o/beta", "kind": "lane", "lane": "beta"}]}, open(rp, "w"))
        self.assertEqual(mr.main(["--graph", gp, "--repos", rp, "--root", self.root]), 1)

    def test_newest_named_commit_is_used(self):
        run(self.repo, "update-ref", "refs/remotes/origin/main", "HEAD")
        self.commit_change("src/a.rs")
        new = subprocess.run(["git", "-C", self.repo, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
        rows, _ = mr.moved(self.graph(("kv", "built", "src/a.rs", f"first {self.sha[:10]} then {new[:10]}")), self.repos, self.root)
        self.assertEqual((rows[0][3], rows[0][4]), (new[:10], 0))


if __name__ == "__main__":
    unittest.main()
