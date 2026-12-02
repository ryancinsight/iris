"""Check the registry-name example against the manifest.

The package publishes as `[package].name` while `[lib].name` keeps the import
path, so a consumer writes one inline-table dependency entry under the key
`[lib].name`. The entry is documented at two sites: the comment in
`Cargo.toml` and the "Registry Name" chapter. Each site must hold exactly one
such entry, and its table must be `{ package = <[package].name>,
version = <[package].version> }` with no other key.

An entry is a one-line `<key> = { ... }` whose key is not the tail of a longer
bare key (a word character, `.` or `-` directly before it). A match inside
quotes or a Markdown span still counts, so a quoted stale copy fails. Not seen:
a quoted key, a table split across lines, a `[dependencies.<key>]` section, a
plain version string, and an entry under another key (`iris_viz`,
`dependencies.iris`).
"""

from __future__ import annotations

from pathlib import Path
import re
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = "Cargo.toml"
CHAPTER = "docs/book/stack_position.md"


def entries(text: str, key: str) -> list[str]:
    """Return every one-line `<key> = { ... }` entry in `text`, in order."""
    pattern = r"(?<![\w.-])" + re.escape(key) + r"\s*=\s*\{[^}\n]*\}"
    return re.findall(pattern, text)


def check_site(root: Path, site: str, key: str, want: dict) -> str | None:
    """Return the failure at one site, or `None` when it holds the entry."""
    try:
        text = (root / site).read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as error:
        return f"{site}: unreadable ({error})"
    found = []
    for entry in entries(text, key):
        try:
            found.append(tomllib.loads(entry))
        except tomllib.TOMLDecodeError as error:
            return f"{site}: entry `{entry}` is not valid TOML ({error})"
    if found != [want]:
        return f"{site}: expected exactly {want}, found {found}"
    return None


def check(root: Path) -> list[str]:
    """Return one failure per site whose example differs from the manifest."""
    try:
        manifest = tomllib.loads((root / MANIFEST).read_text(encoding="utf-8"))
        package = manifest["package"]
        key = manifest["lib"]["name"]
        want = {key: {"package": package["name"], "version": package["version"]}}
    except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError, KeyError, TypeError) as error:
        return [f"{MANIFEST}: cannot derive the example ({error!r})"]
    failures = (check_site(root, site, key, want) for site in (CHAPTER, MANIFEST))
    return [failure for failure in failures if failure is not None]


def main() -> int:
    failures = check(ROOT)
    for failure in failures:
        print(failure, file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
