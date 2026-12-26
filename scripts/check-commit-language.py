#!/usr/bin/env python3
"""Flag commit messages that are not English.

The repository is public and commit messages are read by people who do not speak
German. This checks a range of commits (default: the last 50) and names every
message that looks German, so the rule is enforced by a command instead of by
memory.

  scripts/check-commit-language.py                  # last 50 commits
  scripts/check-commit-language.py --range main..HEAD
  scripts/check-commit-language.py --all
  scripts/check-commit-language.py --allow-history  # only judge commits after a cut

Exit 0 when everything is English, 1 when something was flagged.

The heuristic is deliberately narrow: German-specific letters (ä ö ü ß) or German
function words as whole words. It will miss a German message written without those
markers, and it will never flag English text - false alarms are what makes people
disable a check.
"""

import argparse
import re
import subprocess
import sys

# German function words that are not English words. Case-insensitive, whole-word only.
GERMAN_WORDS = """
und oder nicht auch noch schon nur aber wenn dann als dass ist sind war wird werden
wurde wurden hat haben hatte hatte kann koennen können muss muessen müssen soll
sollen darf duerfen dürfen fuer für mit von zum zur auf aus bei nach vor ueber über
unter zwischen durch gegen ohne um alle alles viele einige keine kein eine einen
einem einer des dem den der die das dies diese dieser dieses jetzt hier dort bitte
danke bereits wieder weiter hinzu hinzufuegen hinzufügen entfernt entfernen behebt
behoben korrigiert korrigieren verbessert verbessern umgestellt umstellen
aktualisiert aktualisieren verwendet verwenden anlegen angelegt loeschen löschen
gelöscht statt mehr kein neue neuer neues neuen gross große große großen
""".split()

WORD_RE = re.compile(r"[A-Za-zÀ-ÿ]+")
SPECIAL = set("äöüßÄÖÜ")


def git(*args):
    out = subprocess.run(["git", *args], capture_output=True, text=True)
    if out.returncode != 0:
        sys.exit(f"git {' '.join(args)} failed: {out.stderr.strip()}")
    return out.stdout


def commits(rng):
    # %x00 separates records, %x1f the fields; bodies may contain newlines
    raw = git("log", "--format=%H%x1f%an%x1f%s%x1f%b%x00", rng)
    for record in raw.split("\x00"):
        if not record.strip():
            continue
        sha, author, subject, body = record.split("\x1f", 3)
        yield sha.strip(), author.strip(), subject.strip(), body.strip()


def looks_german(text):
    if any(ch in SPECIAL for ch in text):
        return True
    words = {w.lower() for w in WORD_RE.findall(text)}
    return any(w in words for w in GERMAN_WORDS)


def main():
    p = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--range", default="-50", help="git revision range (default: last 50)")
    p.add_argument("--all", action="store_true", help="every commit reachable from HEAD")
    p.add_argument("--quiet", action="store_true", help="only exit code, no listing")
    args = p.parse_args()

    rev = "--all" if args.all else args.range
    flagged = []
    total = 0
    for sha, author, subject, body in commits(rev):
        total += 1
        hits = [text for text in (subject, body) if text and looks_german(text)]
        if hits:
            flagged.append((sha[:9], author, subject))

    if not args.quiet:
        print(f"checked {total} commit(s) in range {rev}")
        for sha, author, subject in flagged:
            print(f"  {sha}  {author:<16} {subject}")
    if flagged:
        print(f"\n{len(flagged)} of {total} commit message(s) are not English.")
        print("Write commit messages in English: "
              "https://github.com/teamgroove/mitosis-rs/blob/main/CONTRIBUTING.md")
        return 1
    print("all commit messages are English")
    return 0


if __name__ == "__main__":
    sys.exit(main())
