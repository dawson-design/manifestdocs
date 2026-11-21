# Manifest Docs: architecture

## Language and crates

Rust, split into a library crate and a thin binary crate.

| Crate | Role |
|---|---|
| `manifestdocs-core` | Tree parsing, ID and link resolution, decision records, decision briefs, the local site's page data and rendered HTML, context assembly, budget trimming, checks |
| `manifestdocs` | CLI, GitHub reads, output formatting, the local site's server |

| Need | Choice |
|---|---|
| CLI parsing | `clap` |
| Tree walking that respects `.gitignore` | `ignore` |
| Reading the default branch without a checkout | `git symbolic-ref`, `git ls-tree` and one `git cat-file --batch` process, behind the same file-source interface as the working tree; `gix` later |
| Frontmatter and YAML | `serde` with `serde-saphyr`, plus the tool's own key scan for quoting and line numbers |
| Markdown structure | `pulldown-cmark` |
| The tree's Markdown as HTML | `pulldown-cmark` with its `html` feature, with raw HTML mapped to text, for briefs, nodes, records and supporting docs |
| The local site's pages | One SvelteKit app in `web/` with five views, index, brief, node, record and doc,, built ahead of time with `adapter-static`, hash routing and `bundleStrategy: 'inline'` into one HTML file. The built file is committed, and the binary embeds it with `include_str!`, so building the binary needs no Node. The binary adds the page's data as escaped JSON in a script tag; no network, no CDN |
| The page's look | The [Editorial look](local-site/local-site.md#look): warm paper, one deep green accent, light and dark, with Newsreader, Inter and IBM Plex Mono embedded as WOFF2 subsets, about 250 KB a page. Its own tokens, no component library |
| The page's tests | Vitest for components and Playwright for Chromium, WebKit and Firefox, from disk and from `mfd serve`, with axe accessibility checks |
| Serving the local site | `tiny_http`, which is synchronous, so the binary needs no async runtime for one local, read-only server |
| Keeping open pages current | The page polls `/__mfd/version` once a second and fetches its data again from `/__mfd/data/` when it changes, so Svelte redraws only what changed. Polling needs no long-lived connection, which a synchronous server would hold a thread for, as server-sent events would |
| Working on the page app | `pnpm dev` in `web/` runs Vite's dev server with hot module replacement, passing `/__mfd/*` to a running `mfd serve`, so the app is built into the binary only when it's finished |
| Git history and SHAs | `git` subprocess first, `gix` later |
| GitHub work tree | Read-only `gh api graphql` subprocess, batched per command |
| IDs | The operating system's random source, read from `/dev/urandom` on the macOS and Linux release targets |
| Token estimates | Characters divided by three, with 10% headroom; an exact tokenizer later behind a flag if needed |
| Errors | `thiserror` in core, `anyhow` in the binary |

Shelling out to `gh` reuses the user's auth, SSO and GitHub Enterprise hosts, with no token handling in Manifest Docs.

## Local folder

`.manifestdocs/` is the tool's only local folder. It holds the [tree pointer](tree-format/pointer/pointer.md), which can be committed, and decision drafts from sandboxed runs, which ignore themselves (see [sandbox use](sandbox/sandbox.md)). There's no cache or index: the tool reads the files on every run.

## Future reuse

The core crate can power a `mfd mcp` subcommand for clients without a shell, or other tools that need to read the tree.
