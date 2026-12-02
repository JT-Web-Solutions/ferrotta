# CRUST documentation

This folder holds the user documentation for CRUST. It is written for the people who install CRUST and work in its admin, not for people changing CRUST's source code.

## Languages

Each language has its own folder with the same file names, so a page's translation is always at the same path:

| Folder | Language | Status |
| --- | --- | --- |
| [`en/`](en/index.md) | English | Maintained; the source for every translation |
| `de/` | German | Planned |

Write and update the English page first, then bring the other languages in line with it.

## Writing a page

- Document only what CRUST does today. Say plainly when something isn't possible yet, rather than leaving the reader to find out.
- Write for someone who has never seen CRUST. Explain a term the first time a page uses it.
- Name things exactly as the admin shows them, in bold, such as **Sign in** or **Remember me**.
- Lead each page with what the reader can do there, then give the steps in the order they take them.
- Use sentence case for headings, and one command per code block so it can be copied on its own.
- Update the page in the same change that alters the behavior it describes.
