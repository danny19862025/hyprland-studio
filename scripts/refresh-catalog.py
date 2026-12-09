#!/usr/bin/env python3
"""Refresh data/github-rices.json from GitHub (maintainer tool).

    python3 scripts/refresh-catalog.py            # update star counts + archived flags only
    python3 scripts/refresh-catalog.py --pins     # ALSO move commit pins to each repo's latest
                                                  # commit and print compare links to review

Pins exist so users install code someone has looked at. After `--pins`, open
every printed compare link, review the changes, and only then commit. Remote
installers pinned by SHA-256 (hs_run_remote) are checked and reported, never
updated automatically: review the new script, then edit its checksum by hand.

Needs: git, and the GitHub CLI (`gh`) logged in for star counts.
"""
import argparse
import datetime
import hashlib
import json
import pathlib
import re
import subprocess
import sys
import urllib.request

CATALOG = pathlib.Path(__file__).resolve().parent.parent / "data" / "github-rices.json"


def gh_repo(repo):
    out = subprocess.run(["gh", "api", f"repos/{repo}", "--jq", "[.stargazers_count,.archived]|@tsv"],
                         capture_output=True, text=True)
    if out.returncode != 0:
        return None
    stars, archived = out.stdout.split()
    return int(stars), archived == "true"


def remote_head(url):
    out = subprocess.run(["git", "ls-remote", url, "HEAD"], capture_output=True, text=True)
    return out.stdout.split()[0] if out.returncode == 0 and out.stdout else None


def sha256_of(url):
    with urllib.request.urlopen(url, timeout=20) as resp:
        return hashlib.sha256(resp.read()).hexdigest()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--pins", action="store_true", help="move commit pins to the latest commits (review required)")
    args = ap.parse_args()

    rices = json.loads(CATALOG.read_text())
    review = []
    for r in rices:
        meta = gh_repo(r["repo"])
        if meta:
            r["stars"], r["archived"] = meta
        else:
            print(f"warn: could not read {r['repo']} (is gh logged in?)", file=sys.stderr)

        if args.pins:
            for url, old in sorted(r.get("pins", {}).items()):
                new = remote_head(url)
                if new and new != old:
                    r["pins"][url] = new
                    repo = re.sub(r"^https://github.com/|\.git$", "", url)
                    review.append(f"{r['id']}: https://github.com/{repo}/compare/{old[:12]}...{new[:12]}")
            r["pinned_on"] = datetime.date.today().isoformat()

        for cmd in [r["default_command"], *r.get("distro_commands", {}).values()]:
            for url, want in re.findall(r"hs_run_remote \S+ (\S+) ([0-9a-f]{64})", cmd):
                try:
                    got = sha256_of(url)
                except Exception as e:  # noqa: BLE001 - report and continue
                    print(f"warn: could not fetch {url}: {e}", file=sys.stderr)
                    continue
                if got != want:
                    review.append(f"{r['id']}: remote installer CHANGED — review {url} (new sha256 {got})")

    rices.sort(key=lambda r: -r["stars"])
    CATALOG.write_text(json.dumps(rices, indent=2, ensure_ascii=False) + "\n")
    print(f"Updated {CATALOG}")
    if review:
        print("\nReview before committing:")
        print("\n".join(f"  {line}" for line in review))


if __name__ == "__main__":
    main()
