# md2f

Convert a Markdown file into a standalone HTML page styled like GitHub. Built on [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark).

## Install

```sh
cargo install --path .
```

## Usage

```sh
md2f <INPUT.md> [-o <OUTPUT.html>]
```

- Without `-o`, the output is written next to the input with an `.html` extension.
- The page `<title>` is the first H1 heading, or the input file name if there is none.

## Features

- Self-contained HTML page with [github-markdown-css](https://github.com/sindresorhus/github-markdown-css) embedded.
- GitHub-flavored tables.
- Heading anchors using GitHub-style slugs (`## Getting Started` → `id="getting-started"`). Duplicate headings get `-1`, `-2`, … suffixes, and explicit ids (`## Heading {#custom}`) are respected.

## License

The embedded stylesheet is MIT-licensed; see [assets/LICENSE-github-markdown-css](assets/LICENSE-github-markdown-css).
