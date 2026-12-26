---
id: fd-a8ceae
title: "Local site"
status: draft
summary: "The read-only pages mfd serve and mfd brief render show: briefs to answer, and the specs and records to come back to, in one Editorial look."
---

# Local site

The local site is the set of pages the tool shows in a browser. `mfd serve` shows every page from the docs clone's working tree, to the local machine only. `mfd brief render` writes one brief's page to disk. The site is a place to make decisions and a place to come back to them: a brief links to the records its answers became, a record links back to the question and evidence it came from, and both link to the spec they belong to.

The site only reads. Answers leave the page by paste, as [decision briefs](../decision-briefs/decision-briefs.md#answers) sets out, and the tool still never hosts docs, edits them or renders diagrams.

## Who it's for

- **Main task:** an engineer reads the evidence an agent prepared, answers each open question, and copies the answers back. The main action on a brief page is **Copy answers**, and on the index it's opening the brief waiting on you.
- **Second task:** revisit a decision. Open a spec, see its records and briefs, and follow a record back to the brief question and the evidence it came from.

## Views

Every page is the same app, chosen by the page data's `view`. The app parses the page data with Zod when it loads.

| URL under `serve` | View | Page data |
|---|---|---|
| `/` | Index | The `briefs --json` object, plus the tree's name |
| `/<node path>/briefs/<topic>/` | Brief | The `show <br-id> --json` object, plus rendered HTML |
| `/<node path>/<node>.md` | Node | The `show <fd-id> --json` object, plus rendered HTML, child nodes, records and briefs |
| `/<node path>/decisions/<file>.md` | Record | The `show <dc-id> --json` object, plus rendered HTML, its chain and its brief link |
| Any other `.md` in the tree | Doc | The path, the owning node and rendered HTML |
| Any `.md` with `?raw` | None | The source as plain text |
| Any other file | None | The file as it is |

The tool treats the tree's Markdown as untrusted, because agents write much of it, so only the binary turns it into HTML and the app never parses Markdown. Raw HTML in it shows as text, links are limited to relative paths and `http`, `https` and `mailto`, and a local HTML page runs in a sandboxed frame that can't read a brief's saved answers. The binary adds the page data to the page as escaped JSON in a script tag.

`mfd brief render` writes only brief pages. Links between Markdown files land on rendered pages under `serve`, and anchors use the GitHub heading slugs that [`check`](../data-model.md#defaults-and-edge-cases) matches.

## Shared frame

- **Masthead:** the tree's name, set in the serif, linking to `/`; three sections, **Briefs**, **Decisions** and **Specs**, with the current one underlined; and the live status on the right.
- **Live status:** **Live** under `serve`, **Snapshot** when the page was opened from disk, or **Paused** when the server stops answering, which retries until it's back.
- **Footer:** the source file the page came from, with a **View the Markdown** link to `?raw`, and the docs commit `serve` read.

Light and dark follow the system setting.

## Brief page

From the top:

1. **Header.** A kicker naming the node, "Decision brief" and the round. Then the title, a standfirst from the intro's first paragraph, and a byline: the status as a pill with text, the date, the question count and the brief's ID in mono. A banner appears when the brief is superseded, "Replaced by round 3", and another lists the brief's `check` findings when it has errors. The page still renders what parsed, so a brief caught mid-edit never goes blank.
2. **Contents.** "In this brief" lists each question with its state: Unanswered, Answered with the pick, Proposed by an agent, Decided by a record, or Changed since you answered. It sits beside the questions on wide screens and above them on narrow ones. A skip link jumps to the first unanswered question, and a line names what earlier rounds decided.
3. **Questions.** Each question is a `fieldset` whose legend is "D1. question", set as a serif heading under an italic "Question D1" label:
   - **Facts**, as a ruled row: Blocks, Pick (one or any) and Reversible. A one-way decision, `Reversible: no`, reads "No, a one-way decision" in the recommend colour, with an icon.
   - **Drivers**, as a numbered list headed "What the answer must do".
   - **Context**, labelled "For reference, not an option", with its prose and a gallery of figures. A "current state" baseline goes here.
   - **Recommendation**, as a pull quote headed "The agent recommends", linking to its option.
   - **Options**, as a grid of figure cards, `auto-fill, minmax(250px, 1fr)`: three across on a desktop, two on a tablet, one on a phone. Each card has its media first, then a caption: the letter and label in the serif as the pick control's label, the evidence label in small capitals, **Recommended** where it applies, and the detail. Only the label toggles a pick, so zooming or playing media never changes it. A picked card gets a 2px accent border and a **Your pick** tag, so its state never depends on colour alone.
   - **Answer**, as a row of rounded buttons: Pick, Pick with changes, Other, Revise and Defer. Pick with changes asks "What should change?", Other asks "What instead?" and Revise asks "What should change in the next round?". Notes are always there, and **Clear answer** appears once the question is answered.
4. **Send your answers back.** A band at the end of the page: how many questions are answered, **General notes**, the answer block in mono, and **Copy answers**. A "Copied" status is read out to screen readers. When the clipboard is unavailable, the button selects the block and says "Selected. Press ⌘C to copy". **Clear all answers** offers Undo instead of asking to confirm. The masthead's **Copy answers** link jumps here.

A question decided by an accepted record collapses to "Decided: <record title>", linking to the record. Its options are read-only, it isn't counted in *m*, and it isn't in the answer block. A question whose records are only proposed, such as one [an agent answered](../decision-briefs/decision-briefs.md#answered-by-an-agent), stays open, with a note that reads "Proposed by an agent: <record title>" and links to the record. The engineer answers it as usual, picking the agent's option to agree with it.

**Lightbox.** Each figure is a button named "Zoom: <alt text>" that opens a native `<dialog>`. The caption names the option and repeats the alt text. The arrow keys move between the question's figures, a toggle switches between fit and actual size for large diagrams and true-size screens, and closing returns focus to the figure.

**Media.** Video plays with native controls, muted and looping. A local HTML prototype opens in a sandboxed 16:10 frame with an **Open full size** link.

## Saved answers

The page saves answers in the browser's local storage under `mfd:brief:<br-id>`, keyed by question ID. Each saved answer keeps the question's text and the labels of the options it picked, so the page can tell when the brief changed under it:

- A pick whose option was removed or renamed shows "You picked (c) Mosaic, which is no longer offered". The notes stay.
- A question whose text changed shows "Question reworded since you answered".

Pages opened from disk and from `serve` are different origins, so they don't share saved answers. The Snapshot status says so.

## Index

1. **Waiting on you:** open briefs with questions that have no accepted record, newest first, including briefs an agent answered. Each entry shows the node as a kicker, the title in the serif, a line from its intro, a pill such as "1 of 4 answered" or "2 questions", the round and date, "Your answers are saved in this browser" when there are any, and a thumbnail of the brief's first figure.
2. **Recently decided:** decided, withdrawn and superseded briefs, with how many of their questions have records.
3. **By spec:** each node with briefs, and its counts.

With no briefs, the index says "No briefs yet. Agents write them with `/mfd:brief`" and links to the root spec. A brief with frontmatter errors appears with a **Has problems** pill and its first finding.

## Node, record and doc pages

- **Node page:** a breadcrumb of ancestors as the kicker, the title, the summary as the standfirst, and a byline with the status, the ID in mono with **Copy ID**, repos and work issues. The body renders as an article; a `### Requirement:` heading and its scenarios render as a labelled box, with each scenario's WHEN and THEN lines as a list. Beside the body, or below it on a narrow screen: **Decisions in force**, with superseded ones behind a link; **Briefs**, open ones first; **Child specs**, with status and summary; and **Supporting docs**. A superseded node shows a banner naming its replacement.
- **Record page:** "Decision record" and the node as the kicker, the title, and a byline with the status, who decided and when, and the ID with **Copy ID**. The **Decision.**, **Why.** and **Rejected.** paragraphs render in the serif under italic labels. Beside them: **Chosen from**, a card with the picked option's first figure that links to the brief question; then the topic, source issues, the record it replaces, and the file.
- **Doc page:** a breadcrumb to the owning node, then the rendered body.

## States

| State | What the page shows |
|---|---|
| Agent edits the brief | A polite toast, "Updated: D2 changed", and a **Changed** label on the question until it scrolls into view. Scroll position, focus, the open lightbox and half-typed text stay as they were |
| Picked option removed or renamed | The flag under [Saved answers](#saved-answers), on the question |
| Question reworded | The flag under [Saved answers](#saved-answers), on the question |
| Opened from disk | **Snapshot** in the masthead, and a banner: the page shows the brief as it was rendered, and its saved answers are separate from the served page's |
| Server unreachable | **Paused** in the masthead, and a banner that clears itself when `serve` answers again |
| Brief has errors | A banner listing each finding with its line, above whatever parsed |
| Superseded or withdrawn brief | A banner linking the next round, or saying nobody needs to answer it |
| Empty index | The empty state under [Index](#index) |
| Clipboard unavailable | The fallback under [Brief page](#brief-page) |

## Look

The look is **Editorial**: a reading page, not a dashboard. Warm paper, serif headings, generous measure and one deep green accent, after documentation and publishing tools such as Ghost, GitBook and Notion. It has no themes: every repo gets the same look, and a prototype keeps its own look inside its frame. Evidence images keep their own colours on a white ground in both modes, because they stand for real artwork.

### Colour

| Token | Light | Dark | Use |
|---|---|---|---|
| `paper` | `#FBFAF7` | `#171513` | Page ground |
| `surface` | `#FFFFFF` | `#201D1A` | Masthead, cards, answer block |
| `band` | `#F3F0E8` | `#211E1B` | The answer band, scenario boxes |
| `rule` | `#E7E3DA` | `#34302B` | Dividers and card edges, never meaning |
| `rule-strong` | `#D9D4C8` | `#3A352F` | Rules around fact rows |
| `control` | `#8C8577` | `#7A7368` | Borders of inputs and buttons, 3.2:1 or more |
| `ink` | `#1C1B19` | `#EDE8E0` | Headings and body |
| `ink-2` | `#3E3B35` | `#D3CCC1` | Standfirsts and pull quotes |
| `ink-muted` | `#55524B` | `#BDB6AB` | Secondary text |
| `ink-faint` | `#716D64` | `#9A9388` | Labels and kickers, the lightest text |
| `accent` | `#1E5B47` | `#7FC4A6` | Links, picks, focus, the primary button |
| `on-accent` | `#FFFFFF` | `#0F1A15` | Text on `accent` |
| `accent-soft` | `#E6EFEA` | `#1D2E27` | Open pills, hover on outlined buttons |
| `recommend` | `#8A5A0B` | `#E0B266` | Recommended and one-way labels |
| `recommend-soft` | `#F8EFD9` | `#2E2414` | "Answered n of m" pills |
| `error` | `#A12A1E` | `#F0907F` | Findings |
| `changed` | `#2C5A8C` | `#8FB8E8` | The Changed label and update toast |

Every text token reaches 4.5:1 on `paper`, `surface` and `band` in both modes: `ink-faint` is the lowest, at 4.5:1 on light `band` and 5.4:1 on dark `band`. Each soft fill keeps its text at 6:1 or more. Status always carries text or an icon as well as colour, and the colours that must be told apart, green, ochre and blue, differ in lightness too.

### Type

Three families, each embedded in the page: Newsreader for headings, standfirsts, option labels and pull quotes; Inter for body text and controls; and IBM Plex Mono for IDs, paths and the answer block.

| Style | Family | Size and line | Weight |
|---|---|---|---|
| Page title | Newsreader | 56/60, 40/44 under 600px | 500 |
| Record title | Newsreader | 48/54, 36/40 under 600px | 500 |
| Question | Newsreader | 36/42, 28/34 under 600px | 500 |
| Section | Newsreader | 30/36 | 500 |
| Standfirst | Newsreader | 22/32 | 400 |
| Pull quote and option label | Newsreader | 24/33 and 22/28 | 400 |
| Prose | Inter | 17/28, at most 68ch | 400 |
| Body | Inter | 15/24 | 400 |
| Small | Inter | 13/20 | 400 |
| Kicker | Inter | 12/16, capitals, 0.12em tracking | 600 |
| Mono | IBM Plex Mono | 12/20 and 12.5/20 | 400 |

Italic Newsreader marks labels such as "Question D1" and "Why", never emphasis in running text.

### Space and shape

- Spacing steps: 4, 8, 12, 16, 24, 32, 48, 56 and 72px. Sections sit 56 to 72px apart.
- Content is at most 1200px wide, with a gutter of `max(16px, 4vw)`.
- Cards have a 4px radius, tags 3px, and pills and buttons are fully rounded.
- No shadows, except the 1px accent ring on a picked card. No gradients.

### Focus and motion

- Focus is a 2px `accent` outline, offset 3px, at 7.6:1 in light and 9:1 in dark. Under Forced Colors it falls back to `CanvasText`.
- Transitions last 110ms or 240ms, and stop under `prefers-reduced-motion`.

### Fonts

The page loads nothing from the network, so the fonts are embedded in it as WOFF2 subsets in `@font-face` rules: Newsreader at 400, 500 and 600 with a 400 italic, Inter at 400, 500 and 600, and IBM Plex Mono at 400 and 500. Each subset covers Latin, Latin-1 and the punctuation the page uses. Text outside the subsets falls back to the system serif, sans or mono, so a brief in another script still reads. All three families are under the SIL Open Font License 1.1, and the license ships with the tool's third-party notices. The fonts add about 250 KB to each page, which a committed `index.html` carries too.

## Accessibility

The floor is WCAG 2.2 AA.

- Each question is a `fieldset` and `legend`, with native radios and checkboxes, and the visible option label is the control's accessible name.
- Figures are focusable buttons, and the lightbox returns focus when it closes.
- One polite live region, throttled, announces copying and live updates.
- A skip link goes to the first unanswered question. No `tabindex` is positive.
- Targets are at least 24px, and primary controls at least 44px.
- Proof: axe in Playwright in Chromium, WebKit and Firefox, in both modes and at 390px and 1440px wide, and a manual VoiceOver pass over the choice groups, the lightbox, the answer band and the update toast.

## Serving

`mfd serve` serves the docs clone's working tree:

- Markdown renders as the views above, and `?raw` returns its source as plain text.
- Other files are served as they are, with range requests for video in Safari. An HTML file that isn't the app is sent with `Content-Security-Policy: sandbox allow-scripts`, so a prototype opened full size still can't read saved answers.
- Every response says `Cache-Control: no-store`.

Pages stay current while an agent works. Once a second, an open page asks the server whether its data has changed. When an agent edits a file the page shows, the page fetches its data again and updates in place within about a second. Under `serve`, each media link carries its file's version in the query string, so an image redrawn under the same name shows the new one. The page reloads in full only when the page app itself changes, such as after an upgrade.

The server's own routes are under `/__mfd/`: `version`, a token that changes whenever a file in the tree changes, and `data/<path>`, which returns the page data for any page.

The server only reads. It accepts GET and HEAD, binds to `127.0.0.1`, refuses requests whose `Host` isn't the local address, and serves nothing outside the repo or under a folder or file whose name starts with a dot.

## Requirements

### Requirement: Render one page per brief
`mfd brief render` SHALL write a self-contained `index.html` beside `brief.md` that works from disk with no network.

#### Scenario: Raw HTML in a brief
- WHEN an option's detail contains `<script>alert(1)</script>`
- THEN the page shows that text and runs no script

#### Scenario: Unchanged brief
- WHEN `brief.md` hasn't changed since the last render, and the same version of the tool renders it
- THEN `render` reports `unchanged` and leaves `index.html` as it is

#### Scenario: Offline fonts
- WHEN the page opens from disk with the network off
- THEN it makes no network request, and its headings render in Newsreader

### Requirement: Serve the tree locally
`mfd serve` SHALL serve only to the local machine, only files in the docs clone, and render the tree's Markdown as read-only pages.

#### Scenario: Path outside the repo
- WHEN a request asks for `/%2e%2e/secret.txt`
- THEN the server responds 404 and reads nothing outside the repo

#### Scenario: Foreign Host header
- WHEN a request arrives with `Host: attacker.example`
- THEN the server responds 403 and serves nothing

#### Scenario: Node as a page
- WHEN a browser asks for `/recipes/search/search.md`
- THEN the server responds with the Node view of that node, and `/recipes/search/search.md?raw` responds with its source as plain text

#### Scenario: Prototype opened full size
- WHEN a browser asks for a brief's `grid-proto.html`
- THEN the response carries `Content-Security-Policy: sandbox allow-scripts`, and the prototype can't read the brief's saved answers

### Requirement: Keep open pages current
An open page SHALL show changes to the files it renders within about a second, without a full reload, and keep the engineer's place and answers.

#### Scenario: Edited brief
- WHEN `brief.md` changes while its page is open
- THEN the page shows the change without reloading, marks the changed question, and keeps the scroll position, picks and notes

#### Scenario: Picked option removed
- WHEN the engineer has picked option (c) and the agent removes (c) from `brief.md`
- THEN the page flags the pick as no longer offered, and keeps the notes

#### Scenario: Question reworded
- WHEN the engineer has answered D1 and the agent changes D1's question text
- THEN the page keeps the answer and shows "Question reworded since you answered"

### Requirement: Collapse decided questions
A brief page SHALL show a question that has an accepted record as decided, and leave it out of the answers.

#### Scenario: Decided question
- WHEN D2 has an accepted record whose `brief` is `br-4c9e21a#D2`
- THEN D2 shows "Decided:" with the record's title and link, its options can't be picked, `Answered: n of m` doesn't count it, and the answer block leaves it out

#### Scenario: Proposed by an agent
- WHEN D2's only record is proposed, from an agent's answer
- THEN D2 stays open with "Proposed by an agent:" and the record's link, its options can be picked, and *m* includes it

### Requirement: Copy answers
A brief page SHALL compile its answers into the block that [decision briefs](../decision-briefs/decision-briefs.md#answers) sets out, and put it on the clipboard.

#### Scenario: Keyboard only
- WHEN the engineer answers every question and copies the block using only the keyboard
- THEN each choice, notes box, figure and button can be reached and used, with a visible focus ring, in Chromium, WebKit and Firefox

#### Scenario: General notes
- WHEN the engineer fills in General notes
- THEN the block ends with `General notes:` and their text

#### Scenario: No clipboard
- WHEN the browser refuses clipboard access
- THEN Copy selects the block and says "Selected. Press ⌘C to copy"

### Requirement: Link records back to briefs
A record page SHALL link a record drafted from a brief back to its question.

#### Scenario: Record from a brief
- WHEN a record says `brief: br-4c9e21a#D1`
- THEN its page shows **Chosen from** with the brief's title, the question and the picked option's first figure, linking to the question

### Requirement: Meet WCAG 2.2 AA
Every view SHALL meet WCAG 2.2 AA in light and dark at 390px and 1440px wide.

#### Scenario: Automated check
- WHEN Playwright opens each view and each state in the [States](#states) table
- THEN axe reports no violations

## Later

- Lining options up by view, such as one device or board across all options.
- Colour-blind and greyscale filters on evidence.
- Notes pinned to a point on a figure.
- Filtering and search on the index.
- A per-question toggle to stack options for very wide diagrams.
