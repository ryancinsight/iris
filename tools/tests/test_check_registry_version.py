"""Exercise the registry-example check on real temporary trees."""

from importlib import util
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "check_registry_version.py"
SPEC = util.spec_from_file_location("registry_check", SCRIPT)
CHECK = util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)

VERSION = "0.1.4"
NAME = "iris-viz"
CHAPTER = CHECK.CHAPTER
MANIFEST = CHECK.MANIFEST
BOTH = [CHAPTER, MANIFEST]
FENCE = "`" * 3


def entry(version=VERSION, package=NAME, key="iris", extra=""):
    return f'{key} = {{ package = "{package}", version = "{version}"{extra} }}'


def manifest_text(example, name=NAME, version=VERSION, lib=True, note=""):
    library = '\n[lib]\nname = "iris"\n' if lib else ""
    return f'[package]\n# Consumers write `{example}`.\n{note}name = "{name}"\nversion = "{version}"\n{library}'


def chapter_text(example, before="", after=""):
    body = f"[dependencies]\n{example}\n"
    return f"## Registry Name\n\n{before}{FENCE}toml\n{body}{FENCE}\n{after}\n"


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


class RegistryExample(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="iris-registry-check-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)

    def sites(self, manifest, chapter):
        write(self.root / MANIFEST, manifest)
        if chapter is not None:
            write(self.root / CHAPTER, chapter)
        return [failure.split(":")[0] for failure in CHECK.check(self.root)]

    def test_matching_examples_pass(self):
        for label, version, name in (
            ("current", VERSION, NAME),
            ("next patch", "0.1.5", NAME),
            ("next minor", "0.2.0", NAME),
            ("release candidate", f"{VERSION}-rc.1", NAME),
            ("renamed package", VERSION, "iris-viz-next"),
        ):
            with self.subTest(label):
                example = entry(version, name)
                self.assertEqual(self.sites(manifest_text(example, name, version), chapter_text(example)), [])

    def test_key_order_inside_the_table_is_irrelevant(self):
        swapped = f'iris = {{ version = "{VERSION}", package = "{NAME}" }}'
        self.assertEqual(self.sites(manifest_text(swapped), chapter_text(swapped)), [])

    def test_manifest_change_alone_fails_both_sites(self):
        for label, version in (
            ("patch", "0.1.5"), ("minor", "0.2.0"), ("major", "1.0.0"),
            ("zero appended", f"{VERSION}0"), ("release candidate", f"{VERSION}-rc.1"),
        ):
            with self.subTest(label):
                self.assertEqual(self.sites(manifest_text(entry(), version=version), chapter_text(entry())), BOTH)

    def test_package_rename_alone_fails_both_sites(self):
        self.assertEqual(self.sites(manifest_text(entry(), name="iris-viz-next"), chapter_text(entry())), BOTH)

    def test_extra_key_fails_at_each_site_and_at_both(self):
        for extra in ('git = "https://example.test/iris"', "features = []", "default-features = false",
                      'path = "."', "optional = true", 'registry = "other"', 'branch = "main"',
                      'rev = "abc"', 'invented-by-the-tester = "1"'):
            bad, good = entry(extra=", " + extra), entry()
            with self.subTest(extra):
                self.assertEqual(self.sites(manifest_text(good), chapter_text(bad)), [CHAPTER])
                self.assertEqual(self.sites(manifest_text(bad), chapter_text(good)), [MANIFEST])
                self.assertEqual(self.sites(manifest_text(bad), chapter_text(bad)), BOTH)

    def test_example_without_the_right_package_fails_both_together(self):
        for label, bad in (
            ("no package", 'iris = { version = "0.1.4" }'),
            ("other package", entry(package="iris")),
        ):
            with self.subTest(label):
                self.assertEqual(self.sites(manifest_text(bad), chapter_text(bad)), BOTH)

    def test_one_site_alone_differing_is_named(self):
        for label, bad in (
            ("other version", entry("0.1.1")),
            ("other key", entry(key="iris_viz")),
            ("unquoted version", 'iris = { package = "iris-viz", version = 0.1.4 }'),
            ("removed", "no example here"),
        ):
            with self.subTest(label):
                self.assertEqual(self.sites(manifest_text(entry()), chapter_text(bad)), [CHAPTER])
                self.assertEqual(self.sites(manifest_text(bad), chapter_text(entry())), [MANIFEST])

    def test_missing_chapter_is_named(self):
        self.assertEqual(self.sites(manifest_text(entry()), None), [CHAPTER])

    def test_second_example_with_another_version_fails(self):
        stale = entry("0.1.0")
        for label, text in (
            ("same line before", f"{stale} {entry()}"),
            ("same line after", f"{entry()} {stale}"),
            ("adjacent line before", f"{stale}\n{entry()}"),
            ("adjacent line after", f"{entry()}\n{stale}"),
            ("double-quoted same line", f'{entry()} "{stale}"'),
            ("single-quoted same line", f"{entry()} '{stale}'"),
            ("malformed second example", f'{entry()}\niris = {{ package = "{NAME}", version = 0.1.0 }}'),
        ):
            with self.subTest(label):
                self.assertEqual(self.sites(manifest_text(entry()), chapter_text(text)), [CHAPTER])
                self.assertEqual(self.sites(manifest_text(text), chapter_text(entry())), [MANIFEST])
        prose = f"Older consumers wrote {stale}.\n"
        later_fence = f"{FENCE}toml\n{stale}\n{FENCE}\n"
        for label, chapter in (
            ("prose after the fence", chapter_text(entry(), after=prose)),
            ("prose before the fence", chapter_text(entry(), before=prose)),
            ("second fence after", chapter_text(entry(), after=later_fence)),
            ("second fence before", chapter_text(entry(), before=later_fence)),
            ("double-quoted prose after the fence", chapter_text(entry(), after=f'Older consumers wrote "{stale}".\n')),
            ("single-quoted prose after the fence", chapter_text(entry(), after=f"Older consumers wrote '{stale}'.\n")),
        ):
            with self.subTest(label):
                self.assertEqual(self.sites(manifest_text(entry()), chapter), [CHAPTER])
        for label, note in (
            ("double-quoted comment line", f'# Formerly "{stale}".\n'),
            ("single-quoted comment line", f"# Formerly '{stale}'.\n"),
            ("bare comment line", f"# Formerly {stale}.\n"),
        ):
            with self.subTest(label):
                self.assertEqual(self.sites(manifest_text(entry(), note=note), chapter_text(entry())), [MANIFEST])

    def test_whitespace_around_the_equals_sign_is_accepted(self):
        table = '{ package = "iris-viz", version = "0.1.4" }'
        for label, example in (("none", f"iris={table}"), ("wide", f"iris  =  {table}"), ("tab", f"iris\t=\t{table}")):
            with self.subTest(label):
                self.assertEqual(self.sites(manifest_text(example), chapter_text(example)), [])

    def test_an_entry_split_across_lines_is_not_seen(self):
        split_table = 'iris = { package = "iris-viz",\nversion = "0.1.4" }'
        self.assertEqual(self.sites(manifest_text(entry()), chapter_text(split_table)), [CHAPTER])
        self.assertEqual(self.sites(manifest_text(entry()), chapter_text(f"{entry()}\n{split_table}")), [])

    def test_a_second_example_with_the_key_and_equals_on_two_lines_fails(self):
        split_key = 'iris\n= { package = "iris-viz", version = "0.1.0" }'
        self.assertEqual(self.sites(manifest_text(entry()), chapter_text(f"{entry()}\n{split_key}")), [CHAPTER])

    def test_a_repeat_of_the_correct_example_fails(self):
        self.assertEqual(self.sites(manifest_text(entry()), chapter_text(f"{entry()}\n{entry()}")), [CHAPTER])

    def test_an_example_under_a_key_ending_in_the_real_one_is_ignored(self):
        for key in ("viz_iris", "my-iris", "iris_viz", "ex.iris"):
            with self.subTest(key):
                other = entry("0.1.0", key=key)
                self.assertEqual(self.sites(manifest_text(entry()), chapter_text(f"{entry()}\n{other}")), [])

    def test_manifest_without_a_library_name_fails_once(self):
        self.assertEqual(self.sites(manifest_text(entry(), lib=False), chapter_text(entry())), [MANIFEST])

    def test_missing_manifest_fails_once(self):
        self.sites(manifest_text(entry()), chapter_text(entry()))
        (self.root / MANIFEST).unlink()
        self.assertEqual([failure.split(":")[0] for failure in CHECK.check(self.root)], [MANIFEST])


class CommandLine(unittest.TestCase):
    def run_in(self, root):
        shutil.copy(SCRIPT, root / "tools" / SCRIPT.name)
        environment = {"GITHUB_ACTIONS": "true", "CI": "true"}
        return subprocess.run(
            [sys.executable, "-I", f"tools/{SCRIPT.name}"],
            cwd=root, env=environment, capture_output=True, text=True, timeout=60, check=False,
        )

    def test_exit_status_follows_the_tree_whatever_the_environment(self):
        with tempfile.TemporaryDirectory(prefix="iris-registry-cli-") as name:
            root = Path(name)
            (root / "tools").mkdir()
            write(root / MANIFEST, manifest_text(entry()))
            write(root / CHAPTER, chapter_text(entry()))
            good = self.run_in(root)
            self.assertEqual((good.returncode, good.stderr), (0, ""))
            write(root / CHAPTER, chapter_text(entry("0.1.1")))
            bad = self.run_in(root)
            self.assertEqual(bad.returncode, 1)
            self.assertEqual([line.split(":")[0] for line in bad.stderr.splitlines()], [CHAPTER])


if __name__ == "__main__":
    unittest.main()
