#!/usr/bin/python3
"""BBEdit script: show the cursor line in Skim (SyncTeX forward search).

Needs a SyncTeX file next to the PDF, written by
`tinymist compile --synctex`. Install into
~/Library/Application Support/BBEdit/Scripts/ and run it from the
Scripts menu (assign a shortcut in Menus & Shortcuts). Skim's reverse
search (Shift-Command-click) opens the source in BBEdit when BBEdit is
selected as the editor in Skim's Sync preferences.

The PDF belonging to the source file is the one among Skim's open
documents whose SyncTeX file lists the source as an Input; with several
(say a public and a private variant of the same document), the
frontmost of them. Without any match, Skim's front document.
LaTeX sources work the same way, so the script may serve both.
"""
import gzip
import os
import subprocess
import sys

SOURCE_SUFFIXES = (".typ", ".tex", ".ltx", ".sty", ".cls", ".dtx")
SKIM_BUNDLE = "net.sourceforge.skim-app.skim"

# document paths, front first ("file of document" is not a POSIX path)
LIST_DOCUMENTS = '''
tell application "Skim"
  set out to ""
  repeat with d in documents
    try
      set out to out & (path of d) & linefeed
    end try
  end repeat
  return out
end tell
'''
GO_FRONT = '''
tell application "Skim"
  activate
  go front document to TeX line {line} from POSIX file "{file}" with showing reading bar
end tell
'''


def osascript(script):
    result = subprocess.run(["osascript", "-"], input=script, capture_output=True,
                            text=True, check=False)
    if result.returncode != 0:
        sys.exit("Sync Typst with Skim: " + result.stderr.strip())
    return result.stdout


def skim_app():
    app = os.environ.get("SKIM_APP")
    if not app:
        found = subprocess.run(["mdfind", f'kMDItemCFBundleIdentifier = "{SKIM_BUNDLE}"'],
                               capture_output=True, text=True, check=False).stdout
        app = found.split("\n")[0] or "/Applications/Skim.app"
    return app


def open_pdfs():
    # SYNC_PDFS overrides, for tests
    listed = os.environ.get("SYNC_PDFS")
    if listed is None:
        listed = osascript(LIST_DOCUMENTS)
    return [p for p in listed.split("\n") if p]


def synctex_inputs(pdf):
    """Canonical paths of the sources recorded in the PDF's SyncTeX file."""
    base = pdf[:-4] if pdf.endswith(".pdf") else pdf
    for name, opener in ((base + ".synctex.gz", gzip.open), (base + ".synctex", open)):
        if not os.path.isfile(name):
            continue
        with opener(name, "rt", encoding="utf-8", errors="replace") as f:
            for line in f:
                if line.startswith("Content:"):
                    break
                if line.startswith("Input:"):
                    path = line.rstrip("\n").split(":", 2)[2]
                    yield os.path.realpath(os.path.join(os.path.dirname(pdf), path))
        return


def pdf_for(source):
    target = os.path.realpath(source)
    for pdf in open_pdfs():
        if target in synctex_inputs(pdf):
            return pdf
    return None


def main():
    source = os.environ.get("BB_DOC_PATH")
    if not source or not source.endswith(SOURCE_SUFFIXES):
        return
    source = os.path.abspath(source)
    line = os.environ.get("BB_DOC_SELSTART_LINE", "1")

    pdf = pdf_for(source)
    if pdf is None:
        osascript(GO_FRONT.format(line=line, file=source))
        return
    displayline = os.path.join(skim_app(), "Contents/SharedSupport/displayline")
    os.execv(displayline, [displayline, "-b", line, pdf, source])


if __name__ == "__main__":
    main()
