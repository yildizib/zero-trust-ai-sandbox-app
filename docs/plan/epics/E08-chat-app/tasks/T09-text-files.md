---
id: T09
epic: E08
title: Attach text files
status: created
issue:
branch:
pr:
---
## Goal
The user can ask about a text file without copying its content by hand.

## Acceptance criteria
- E08-C40: A text file (for example .txt, .md, .csv or source code) can be added by choosing or dropping it, and its name and size are shown before sending.
- E08-C41: The content passes the same filter as a typed message; a planted secret in a file is masked.
- E08-C42: Images, PDF and other files that are not plain text are refused with a reason, also when the file name ends in .txt.
- E08-C43: A file over the size limit is not cut silently; the user is told and decides.
- E08-C44: The webview receives no general access to files, only to the one the user chose.

## Out of scope
- Images and PDF (why: the filter cannot read text inside images; the document extractor is Phase 1)
- Editing or watching files (why: files plugin, Phase 1)

## Notes
Done before T08, which accepts the whole milestone. Decided 2026-12-20.
