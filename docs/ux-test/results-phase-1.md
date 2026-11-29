# Phase 1 UX test results

Results for the plan in [`README.md`](README.md). Run started 2026-11-28.

- **Build:** `dd971a0`, release, `stede 0.0.1`
- **Host:** macOS 27.2.1, Apple silicon, Rust 1.99.1
- **Automated checks:** `just ci` passes (233 tests), and so does `just dep-age`
- **Main terminal:** iTerm2 3.7.9, 150x38 (not one of the plan's target terminals). The whole plan runs here first
- **Agent run (`ux-tester`):** 2026-11-28, tmux 3.8 (`default-terminal tmux-256color`, `escape-time 10`), 150x38 unless a case says otherwise, `COLORTERM=truecolor`, `XDG_CONFIG_HOME` set to an empty folder of the agent's own. Cases that create, edit or configure files ran on a copy of `docs/ux-test/fixtures` with `git init` run in it. Colors were read with `capture-pane -e` and compared with the theme values in `crates/stede-core/src/theme.rs`. A tmux pass says nothing about a real terminal (see "What the agent's run can't show" in the plan). Timings come from polling the screen; the helper polls every 0.1–0.15 s, so a time such as 0.46 s is an upper bound, not a measurement of the app. The machine slept once, during section 7: sections 1–6 ran before it in one stretch, and section 7 was run again after it

## Summary for review

**Verdicts after review (83 cases):** 72 Pass, 5 Pass (functional), 6 Fail. 3.7 and 8.7 are Blocked (no WSL). The agent reported 74, 4 and 5; the review changed 6.3 and 7.2, as noted below.

| Fail | What happens | Next |
| --- | --- | --- |
| 3.7c | No folder-cap message on macOS, which has no cap | Q6 |
| 4.5 | The raw pane wraps mid-word | Q2 |
| 5.5 | Note and Warning alerts are the same color | Q8 |
| 6.7 | A resize inside a long wrapped line moves the reading place | F12 |
| 7.2 | At the second `/code` match, the rendered pane doesn't show it | Q10 |
| 7.7 | The "not a valid regex" note is lost when nothing matches | F13 |

**Main session's check of the agent's work**

- Reproduced in a separate tmux harness: 6.7, 7.7, F8 and the Q10 behavior. Spot checks of 2.5 and 7.12 matched. 5.5 and the macOS part of 3.7c were checked in the source. 4.5 also shows in the owner's iTerm2 screenshot.
- Code, fixtures, the user guide and the lockfile are unchanged, and `~/.config/stede` doesn't exist.
- **7.2 changed to Fail:** the agent passed it with Q10. At the second `/code` match, the rendered pane doesn't show the match, though the case says it follows.
- **6.3 changed to Pass (functional):** the agent marked it Pass, but "smoothly" wasn't judged. `usability.md` L5 covers it.
- The rows marked "Pass, see F<n>" passed with a defect noted. Read the finding before treating the case as clean.
- I didn't rerun every question's reproduction steps; the agent reports that it did, except that tmux can't show Q1's image. Use a new terminal tab for them: they leave `XDG_CONFIG_HOME` set in the shell.

**Reproduce the two fails that have no open question** (from the repo root, 150x38, in a new tab):

```sh
export XDG_CONFIG_HOME="$(mktemp -d)"
target/release/stede docs/ux-test/fixtures/long.md
```

- 6.7 (F12): press `j` 40 times and note the first word in each pane. Narrow the window to about 100 columns: both panes jump to earlier text. Widen it again and they return.

```sh
export XDG_CONFIG_HOME="$(mktemp -d)"
target/release/stede docs/ux-test/fixtures/tour.md
```

- 7.7 (F13): type `/(x` and press `Enter`. The status line says only `pattern not found: (x`.

**Owner's decisions (2026-11-29):** the recommendations below are accepted, except for Q1 and Q5. There the current behavior is what's wanted, so their recommendations aren't taken up and nothing changes. The fixes are steps 12 to 15 in [`phase-1.md`](../phase-1.md). The first run's section verdicts describe the build tested (`dd971a0`). The findings and questions tables also take in the retest.

**Waiting on the owner:** the usability round in [`usability.md`](usability.md), and F16, F18, Q12 and Q13 from the [retest](#retest-2026-11-29-a6edfb6).

## Terminal probe

`stede --probe`, run by the owner on 2026-11-28 and read from screenshots.

| Check | iTerm2 3.7.9 | Ghostty 1.4.0 | kitty 0.44.0 |
| --- | --- | --- | --- |
| `<C-w>`, `<C-h>`, `<C-l>`, `<F1>`, `<Esc>` | Pass | Pass | Pass |
| Truecolor | Pass | Pass | Pass |
| kitty text sizing (OSC 66) | Not supported: the sample word doesn't appear at all | Not supported: the sample word doesn't appear at all | Pass, double size |
| Sixel | Pass | Not shown | Not shown |
| kitty graphics | Pass, see F2 | Pass | Pass |

`<S-Tab>` and `<A-x>`, which the probe also asks for, weren't pressed. The Phase 0 table doesn't list them.

For later heading work: Ghostty and iTerm2 both drop the text inside an OSC 66 sequence, so STEDE.md must know a terminal supports text sizing before it sends one.

## Findings

| ID | Case | Severity | What happened | Cause | Status |
| --- | --- | --- | --- | --- | --- |
| F1 | 1.4 | Minor | `--help` lists `-V, --version` with no description | `USAGE` in `crates/stede-tui/src/main.rs` (verified by reading `--help`) | Fixed (retest, a6edfb6) |
| F2 | Probe, iTerm2 | Minor | Before any typing, the key echo shows `<A-_>`, `G`, `O`, `K`, `<A-Bslash>` | Likely iTerm2's reply to the kitty graphics sample, read as keys (inferred from the keys; raw bytes not captured). The sample sends no image id and no `q=2` (`kitty_square`, `crates/stede-tui/src/probe.rs`). Phase 1's reader sends no graphics; later image support must expect replies | Open: waits for image support |
| F3 | 1.1, iTerm2 | Minor | The probe's green kitty graphics square showed over the Raw pane's left border, at the same screen position as in the probe. It was gone in the 1.2 screenshot | The probe never deletes its image (inferred; not reproduced) | Closed: behaves as wanted (Q1) |
| F4 | 1.2, 4.5 | To decide | The raw pane wraps at the exact cell, splitting words (`inline c` / `ode`). Case 4.5 expects wrapping by words. The rendered pane does wrap by words | `wrap_rows_mapped` and `row_count` in `crates/stede-core/src/text.rs` have no word breaking (inferred from the code; the split is verified in tmux) | Fixed (retest, a6edfb6) |
| F5 | 2.6 | Minor | In the rendered pane, front matter wraps at the exact cell like code: at 40 columns `tags: [test, r` / `eader]`, and `title: The GFM` / ` tour` with a leading space on the next row. Prose in the same pane wraps by words | Inferred: front matter is drawn as preformatted text. Whether it should wrap by words is the same call as Q2 | Fixed (retest, a6edfb6) |
| F6 | 3.7c | To decide | On macOS no message about the 4,096-folder cap ever appears, though the plan and the guide say it will | **Verified**: on macOS the whole tree is one recursive FSEvents watch, with no cap (`deep_walk`, `crates/stede-services/src/lib.rs`). The docs don't mention the exception | Docs fixed (retest, a6edfb6); 3.7c needs a Linux run |
| F7 | 3.2, 3.8 | To decide | The tree sorts names as plain text: `f1.md`, `f10.md`, `f100.md`, then `f2.md` | Not looked into | Fixed (retest, a6edfb6) |
| F8 | 4.1 | Minor | In the raw pane, an alert's first line (`> [!NOTE]`, `> [!WARNING]`) is uncolored; the lines under it are in `md.quote` | Inferred: the raw pane colors from comrak's block ranges, and the alert's range or its child's starts after the marker line | Fixed (retest, a6edfb6) |
| F9 | 4.8 | Minor | The pane's "can't open" message is cut at the pane edge instead of wrapped: with the tree open, `…(20.1 MiB; the limit` and the rest is lost | Not looked into | Fixed (retest, a6edfb6) |
| F10 | 5.5 | To decide | The Note and Warning labels and bars are the same color in both built-in themes (`#7aa2f7` dark, `#2e5ab8` light) | **Verified**: `alert_color` (`crates/stede-tui/src/rendered.rs`) borrows `ui.accent` for Note and `md.heading` for Warning, and each theme gives both the same value | Fixed (retest, a6edfb6) |
| F11 | 5.5 | Minor | The guide says `md.quote` colors "the alerts' bar"; each alert's bar is drawn in its label's color | **Verified** in `alert_color`'s use for the bar, `crates/stede-tui/src/rendered.rs`. A guide error | Fixed (retest, a6edfb6) |
| F12 | 6.7 | Minor | Resizing while the top of the view is inside a long wrapped line moves both panes to another place in it (`word312` at 150 columns, `word202` at 100, about `word115` at 60); unwrapped lines keep their place | Inferred: the view keeps its top as a line and a row within it, not as a position in the text, so a row means different text at another width. It matters more while Raw wraps at the cell (F4) | Fixed for Raw; with Rendered leading the place still moves a little, F18 (retest, a6edfb6) |
| F13 | 7.7 | Minor | When a pattern isn't a valid regex and the plain text isn't found either, the status line says only `pattern not found: (x`; the note that it was searched as plain text is dropped | Inferred from `app.rs` (`search.confirm`): the note is added only after `search_step` succeeds and only if no message is set, so a not-found result wins | Fixed (retest, a6edfb6) |
| F14 | 9.6, 9.10 | Minor | The `Config problems` window cuts a long path at its edge, so the file name can be lost (here `…/uxtest/fx/.` and `…/uxtest/xdg-`, with `local.toml` and `config.toml` cut off). The repo's own fixture path is short enough to fit at 150 columns | Not looked into; no wrapping or shortening of the path row | Fixed (retest, a6edfb6) |
| F15 | 9.11 | To decide | In 16 colors, `md.code`, `md.meta`, `md.rule`, `ui.border` and `ui.linenr` all become ANSI 8, so code can't be told from front matter or line numbers | **Verified** by the captured codes; `nearest_16` (`crates/stede-tui/src/ui.rs`) picks by distance to xterm's defaults | Fixed (retest, a6edfb6) |
| F16 | Retest, 4.6 (exploring) | Minor | The raw pane breaks rows inside emoji sequences: a skin-tone emoji splits as `👍` / `🏽` and a family emoji as `👨‍` / `👩‍👧`, rows end half empty, and the rows holding a split sequence come out one or two cells short, so the right border moves left there. Rendered draws the same lines whole. Plain emoji, CJK, accents and flags are fine | **Verified** in the code: `walk` and `drawn` in `crates/stede-core/src/text.rs` measure and break per `char` (`UnicodeWidthChar`), not per grapheme cluster, so `👍🏽` counts 4 cells and `👨‍👩‍👧` 6, and a break can fall between them. The split is verified in tmux | Open: for the owner. The old cell wrapping also went character by character (from its code), so this predates the retest’s changes |
| F17 | Retest, 6.5 | Minor | `Enter` in Rendered, in a long block, sends Rendered back to the block's start along with Raw (`long.md`: `word237` → `word1`), so the reader loses their place. The build tested first left Rendered where it was | **Verified**: `rendered.jump` (`crates/stede-core/src/app.rs`) calls `rendered_follow_raw()` right after placing Raw at the block's first line; compared with a build of `dd971a0` | Fixed after the retest |
| F18 | Retest, 6.7 | Minor | With Rendered leading, a resize inside a long paragraph moves its top text a few rows (`word327` → `word340` at 100x30, `word316` at 200x50), so the words that were at the top can be just above the view. Raw leading keeps its text exactly, and going back restores both | Inferred: step 12 keeps Rendered's share of its top block, not a place in the text, and rows don't hold a constant number of words | Open: for the owner |
| F19 | Retest, 7 (exploring) | Minor | A match on an alert's marker (`> [!WARNING]`, `> [!NOTE]`) is the current match in Raw, but Rendered lights the alert's label (`Warning`, `Note`) only as an ordinary match, so at that jump Rendered shows no current match | Inferred: Rendered matches the text as drawn, where the label is drawn text, but the current match is placed by source position, and the label has none that matches | Fixed after the retest |

## Open questions

| ID | Question | Section | Decision |
| --- | --- | --- | --- |
| Q1 | Does the probe's kitty image stay on screen after `stede --probe` exits (F3)? | 1 | No change: behaves as wanted |
| Q2 | Should the raw pane wrap by words (F4)? | 1 | Accepted: step 12 |
| Q3 | Should level 1 and 2 headings keep both the underline and the rule (O1)? | 1 | Accepted: step 13 |
| Q4 | Should opening a folder put focus on the tree (O2)? | 1 | Accepted: step 14 |
| Q5 | Are the unfocused pane titles and borders too faint (O3)? | 1 | No change: behaves as wanted |
| Q6 | Is the 4,096-folder cap Linux-only, and should the plan and guide say so (F6)? | 3 | Accepted: step 14; 3.7c still needs a Linux run |
| Q7 | Should the tree sort numbers naturally (F7)? | 3 | Accepted: step 14 |
| Q8 | Should each alert kind have its own color (F10, F11)? | 5 | Accepted: step 13 |
| Q9 | Should a table fall back to plain rows before it breaks words in cells? | 5 | Accepted: step 13 |
| Q10 | When Raw is on its last page, should Rendered still show the block at Raw's top? | 7 | Accepted: step 14 |
| Q11 | Should the 16-color fallback keep hues apart rather than take the nearest color (F15)? | 9 | Accepted: step 13 |
| Q12 | Should a CJK word in a table cell count as a word for the plain-rows fallback? | Retest, 5 | Open |
| Q13 | After `Enter` in the rendered pane, should Rendered stay where it was (F17)? | Retest, 6 | Partly settled: F17’s fix is (b), except that neither pane leads until a scroll or search. Option (a) is for the owner |

## Observations

The owner's notes for section 10 of the old plan (now [`usability.md`](usability.md)). None of these fails a case. Each is now an open question, so the owner's view goes there.

| ID | Seen in | Observation | Now |
| --- | --- | --- | --- |
| O1 | 1.2 | Level 1 and 2 headings have a terminal underline and also a rule on the next row, so they look underlined twice. The code does both on purpose (`content_rows`, `crates/stede-tui/src/rendered.rs`) | Q3 |
| O2 | 1.1 | Opening a folder puts focus on Raw, though the message says to pick a file in the tree | Q4 |
| O3 | 1.1 | Unfocused pane titles and borders are very faint on the owner's dark teal iTerm2 background (read from a screenshot) | Q5 |

## Section 1: Starting

**Summary:** 6 cases in 10 rows, all Pass: 1.1, 1.2 and 1.6 by the owner in iTerm2 and again by the agent in tmux, and 1.3–1.5 by the agent both without a TTY and in tmux. 1.4 passes with F1. Nothing in the section is left to judge, but five things the owner saw in iTerm2 are open: Q1–Q5.

| Case | Result | What was checked |
| --- | --- | --- |
| 1.1 (iTerm2, owner) | Pass | Screenshot. See F3, O2, O3 |
| 1.1 (tmux) | Pass | Raw, Rendered and `Files: fx` panes left to right (`fx` is the agent's fixture copy); only Raw has the accent border (`#7aa2f7`, title bold), the others `ui.border` `#3b4261`. Both reader panes say `No file open: pick one in the file tree`. Tree: `▸ guides/`, `long.md`, `notes.txt`, `tour.md`, `wide.md` |
| 1.2 (iTerm2, owner) | Pass | Screenshot. See F4, O1 |
| 1.2 (tmux) | Pass | `Raw: tour.md` and Rendered both show the file; the tree is a one-column strip on the right reading `F i l e s` down, in `ui.strip.*` colors. Status line ` NORMAL   tour.md` |
| 1.3 (no TTY) | Pass | `stede: docs/ux-test/fixtures/does-not-exist.md: no such file or folder`, exit 1 |
| 1.3 (tmux) | Pass | Same message, exit 1; the alternate screen never opened (`alternate_on` 0, cursor shown) |
| 1.4 (no TTY and tmux) | Pass, see F1 | `--help` prints usage, exit 0; `--version` and `-V` print `stede 0.0.1`, exit 0; neither opens the alternate screen |
| 1.5 (no TTY and tmux) | Pass | `stede: unknown option --bogus`, then the usage, exit 2 |
| 1.6 (iTerm2, owner) | Pass | Confirmed by the owner |
| 1.6 (tmux) | Pass | Open `tour.md`, `jj`, then `ZZ`; again with `ZQ`. Each time exit 0, `alternate_on` 0, `cursor_flag` 1, the next output at column 0 of row 1, and `capture-pane -e` shows no color or style left on the screen |

**Open questions:** Q1, Q2, Q3, Q4, Q5

### Q1: Does the probe's kitty image stay on screen after `stede --probe` exits (F3)?

- **Why it's open:** The owner saw the probe's green square over the Raw pane in iTerm2 in 1.1. It needs a terminal that draws kitty graphics, and tmux draws none, so the agent could run the steps but not see the result. Not reproduced yet.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  target/release/stede --probe
  target/release/stede docs/ux-test/fixtures
  ```
  1. In iTerm2 at 150x38, run the first two lines. Note where the green square is drawn, then press `qq`.
  2. Run the third line straight away, without clearing the screen.
  3. Press `ZZ`, run `clear`, and run the third line again.
- **You'll see:** in step 2 (reported), the green square over the Raw pane's left border, at the place it was in the probe. Step 3 is the control: there should be no square.
- **Expected, by the plan or guide:** nothing from the probe left behind. The plan's 1.1 expects only the three panes.
- **Options:** (a) the probe deletes its image before it exits (kitty graphics `a=d`), and gives it an id with `q=2` so the reply in F2 goes away too; (b) leave it, since only the probe draws images in phase 1, and fix it with image support. Recommendation: (a). It's a small change, and the probe is the first thing the plan tells a person to run in each terminal, so every compatibility pass would start with this artifact.

### Q2: Should the raw pane wrap by words (F4)?

- **Why it's open:** the plan (4.5) expects the long line to wrap "by words", and the raw pane breaks at the exact cell. The fix is a design call: where a wrapped row may break, and how the counts and the scroll mapping follow.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  target/release/stede docs/ux-test/fixtures/tour.md
  ```
  1. In a 150x38 window, look at line 8 of the raw pane.
  2. Press `ZZ`, then run `target/release/stede docs/ux-test/fixtures/long.md` with the same settings and look at line 5.
- **You'll see:** line 8 breaks as `` `inline c `` / `` ode`, a [link]…example. `` / `com. A footnote follows.[^1]`, cutting words at the pane edge. In `long.md`, line 5's second row ends `word2` and the third starts `1 word22`, and so on down the line.
- **Expected, by the plan or guide:** 4.5: "It wraps by words onto many rows". The guide says nothing about how the raw pane wraps.
- **Options:** (a) wrap at spaces, falling back to a cell break only for a word wider than the pane, in `wrap_rows_mapped` and `row_count` together, so scroll sync and search placement still use one row map; (b) keep cell wrapping and change 4.5 to match; (c) make it a setting (`[editor] wrap = "word" | "char"`), with word as the default. Recommendation: (a) before the owner relies on the raw pane, as the main session suggested. Breaking mid-word makes prose hard to read, and phase 2 will write in this pane, where Vim users expect `linebreak`-style wrapping. Leave the setting (c) for later; nothing needs it yet. It affects 4.5, 6.3 and 7.10; see the notes there.

### Q3: Should level 1 and 2 headings keep both the underline and the rule (O1)?

- **Why it's open:** the plan (5.1) asks for level 1 and 2 headings underlined; the renderer underlines the text and also draws a rule under it (`━` for level 1, `─` for level 2), on purpose. The owner saw it as underlined twice.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  target/release/stede docs/ux-test/fixtures/tour.md
  ```
  1. Look at `The GFM tour` and `Lists` at the top of the rendered pane.
- **You'll see:** each heading in the heading color, bold and underlined, with a row of `━` (level 1) or `─` (level 2) as long as the text on the next row.
- **Expected, by the plan or guide:** 5.1: "Headings stand out (level 1 and 2 underlined)". The guide's drawing shows a rule under `Title` and doesn't say whether the text is underlined too.
- **Options:** (a) keep the rule and drop the terminal underline, so a heading reads like the guide's picture and the two levels differ by their rule; (b) keep the underline and drop the rule, which saves a row per heading; (c) keep both. Recommendation: (a). The rule already marks the level (heavy or light), and an underline right above it adds nothing but noise. Then change 5.1's wording to "a rule under level 1 and 2".

### Q4: Should opening a folder put focus on the tree (O2)?

- **Why it's open:** with a folder and no file open, the reader panes say "pick one in the file tree", but focus is on Raw, where no key does anything useful. The user needs `<C-l>` twice to reach the tree.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  target/release/stede docs/ux-test/fixtures
  ```
  1. Look at which pane has the accent border, then press `j`.
- **You'll see:** Raw has the accent border and bold title; `j` changes nothing on screen. In the tree, the selected `▸ guides/` is bold (the unfocused selection; folders are always in the accent color), so the tree looks ready to use though it has no focus.
- **Expected, by the plan or guide:** 1.1 asks only that "one pane has the accent border". The guide doesn't say which.
- **Options:** (a) focus the tree when a folder opens with no file; (b) keep Raw and change the message to name the keys; (c) a setting for the starting pane. Recommendation: (a), as the main session suggested. Nothing in this run argues against it: a single file still starts in Raw with the tree folded (1.2), so only the folder case changes. When the tree then opens a file, focus could stay in the tree (as now, 3.4) so `j` keeps browsing.

### Q5: Are the unfocused pane titles and borders too faint (O3)?

- **Why it's open:** it depends on the terminal's background, which the theme doesn't set. The agent can only measure it.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  target/release/stede docs/ux-test/fixtures
  ```
  1. Look at the `Rendered` and `Files: fixtures` titles and borders.
- **You'll see:** both drawn in `ui.border` (`#3b4261`), titles not bold. Measured contrast of `#3b4261`: 1.7:1 on Tokyo Night's own background `#1a1b26`, 2.1:1 on black, 1.3–1.5:1 on dark teals such as `#073642` and `#002b36`. Line numbers (`ui.linenr`) use the same color. The focused border (`#7aa2f7`) is 5–8:1 on the same backgrounds.
- **Expected, by the plan or guide:** the plan doesn't set a contrast. The guide says `ui.border` is for unfocused borders, and the user can change it.
- **Options:** (a) draw unfocused titles in `ui.dim` (`#737aa2`, 3–5:1) and keep `ui.border` for the lines, so a pane is still named clearly; (b) lighten `ui.border` itself, at some cost to how strongly focus stands out; (c) leave it, and tell users to set `ui.border`. Recommendation: (a), and check `ui.linenr` in the same pass, since it shares the color. The owner should judge it in iTerm2 with their own background.

## Section 2: The panes and the layout

**Summary:** 7 Pass. Focus, folding, `<leader>z`, the last-pane guard, resizing down to 1x1 and back, and a live `tree_side` change all behave as the plan says. A person still has to judge how the strips and the narrow layouts look in a real terminal. One new minor finding from the resize case: front matter in the rendered pane wraps mid-word (F5).

| Case | Result | What was checked |
| --- | --- | --- |
| 2.1 | Pass | Folder open, focus starts on Raw. `<C-l>` ×3 goes Raw → Rendered → Files and stops; `<C-h>` ×3 comes back and stops; `<C-w>l` ×2 and `<C-w>h` ×2 the same. Each time only the focused pane's border is `#7aa2f7` with a bold title; the others are `#3b4261` |
| 2.2 | Pass | `<leader>r`, `<leader>p`, `<leader>e`: each pane becomes a one-column strip at its edge (`R a w`, `R e n d e r`, `F i l e s` down the column, `ui.strip.*` colors on every row), the other two widen to fill the screen, and the second press restores the 59/59/30 layout. Folding the focused Raw pane moves focus to Rendered |
| 2.3 | Pass | Folder open, `<leader>e`, `<C-l>` to Rendered, `<C-l>`: the tree opens and takes focus. Same with a single file, where the tree starts folded |
| 2.4 | Pass | With Rendered folded, `<leader>z` in Raw: Raw fills the screen and the other two are strips; `<leader>z` again restores Raw, the Rendered strip and the tree exactly as before |
| 2.5 | Pass | Rendered and tree folded, `<leader>r` on Raw: Raw stays open and the status line says `Raw is the only open pane`. The same after `<leader>z` |
| 2.6 | Pass | With `tour.md` open: 150x38 → 80x38 → 40x20 → 20x10 → 20x5 → 12x4 → 5x3 → 1x1 → 150x5 → 150x38. No crash; every size draws whole boxes (at 5x3 just the corners); text rewraps at each width; back at 150x38 the screen matches the first capture, top line and tree scroll included. See F5 |
| 2.7 | Pass | `.stede/local.toml` written while open with `[ui] tree_side = "left"`: the tree moved to the left in 0.46 s; set back to `"right"`, it moved back in 0.46 s |

**Open questions:** none

## Section 3: The file tree

**Summary:** 11 cases run: 8 Pass, 2 Pass (functional) (3.7b and 3.8: "feel the same" and "smooth" are left to a person), 1 Fail (3.7c: no message about the 4,096-folder cap, because on macOS the whole tree is one recursive watch with no cap; the plan and guide don't say so, Q6). 3.7 is Blocked: there's no WSL here. Tree order is plain text order (`f1`, `f10`, `f100`), which no case asks about (Q7).

| Case | Result | What was checked |
| --- | --- | --- |
| 3.1 | Pass | `guides/` first, then `long.md`, `notes.txt`, `tour.md`, `wide.md`. No `ignored.md`, `.hidden.md`, `.gitignore` or `.git` |
| 3.1b | Pass | With `.stede/` made and `guides/` open (plus a dotfile in `guides/`): `H` adds `.gitignore`, `.hidden.md` and the dotfile inside `guides/`, title `Files +hidden: fx`. `I` too: `.stede/` and `ignored.md` appear, title `Files +hidden +ignored: fx`. `H` again: `ignored.md` only, `Files +ignored: fx`. `I` again: back to the start. `.git` never shows |
| 3.1c | Pass | `[tree] show_hidden = true` written while open: dotfiles show in 0.46 s, title `+hidden`. `H` hides them. The file rewritten with the same contents, then `touch`ed: still hidden after 1.5 s each |
| 3.2 | Pass | In the fixtures and in a folder of 5,000 files: `j`, `k`, `↓`, `↑`, `gg`, `G` move the selection (reverse video when the tree has focus). `G` shows `f999.md` on the last row; 300 `j` sent at once land in under 0.5 s with the selection on the bottom row; 300 `k` bring it back to the top |
| 3.3 | Pass | `l` on `guides/` and on `nested/` opens them in place (`▸` becomes `▾`). `h` on `deep.md` selects `nested/`; `h` closes it; `h` on closed `nested/` selects `guides/`; `h` closes it. `→` and `Enter` open and close, `←` closes |
| 3.4 | Pass | `l` on `tour.md`: both reader panes show it, Raw's title reads `Raw: tour.md`, the status line `tour.md`. Focus stays on the tree |
| 3.5 | Pass | `l` on `notes.txt`: Raw shows its two lines (in `md.code` green); Rendered shows one code band (`md.code.bg`) labelled `txt` |
| 3.6 | Pass | `touch new.md` in the fixture copy: in the tree after 0.46 s (twice); `rm`: gone after 0.07 s (twice). A file added in the open `guides/` and in `guides/nested/` shows the same way |
| 3.7 | Blocked | Needs WSL with a folder under `/mnt/c/`; this host is macOS. Left to a person |
| 3.7b | Pass (functional) | A git repo in the scratch folder: 2,000 tracked folders and an ignored `node_modules` of 20,000 folders. Drawn within 0.75 s of start. Tree key-to-screen time 9 ms median (same as the 5-file fixtures) at rest; 11 ms median, 13 ms max over 60 keys while `git checkout` switched 2,000 changed files six times and a "build" wrote 10,000 folders into an ignored `target/`. `stede` CPU 6% just after, 0% two seconds later, 15 MB resident. How it feels in a real repo is left to a person |
| 3.7c | Fail | 5,000 folders in one folder: starts normally, and the tree and keys are as fast as anywhere (9 ms). But no message ever appears: the status line polled every 20 ms for 4 s showed only `NORMAL`, on two clean starts. Cause (**verified** in `deep_walk`, `crates/stede-services/src/lib.rs`): on macOS the whole tree is one recursive FSEvents watch, so there's no cap to reach and no notice. Folders past the first 4,096 are watched (a file added in `d999/` showed). The plan and the guide state the cap without that exception. Q6 |
| 3.8 | Pass (functional) | 5,000 files: listed and drawn within 0.75 s of start; keys answer in 9 ms; 300 `j` in under 0.5 s. Whether scrolling looks smooth is left to a person |

**Open questions:** Q6, Q7

### Q6: Is the 4,096-folder cap Linux-only, and should the plan and guide say so?

- **Why it's open:** 3.7c fails on macOS because the behavior it checks doesn't exist there, by design. Either the docs or the case has to change, and the case still needs a run on Linux.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  deep="$(mktemp -d)"
  (cd "$deep" && mkdir d{1..5000})
  target/release/stede "$deep"
  ```
  1. Watch the status line for a few seconds.
- **You'll see:** on macOS, only ` NORMAL`. No message about 4,096 folders.
- **Expected, by the plan or guide:** 3.7c: "says once that only the first 4,096 folders are watched". The guide: "It watches at most 4,096 folders, and says so once if there are more".
- **Options:** (a) change the guide to "On Linux (and other systems without a recursive watch), it watches at most 4,096 folders…; on macOS the whole folder is watched", and mark 3.7c as Linux only; (b) apply the cap on macOS too, for the same behavior everywhere, at the cost of a worse watch; (c) leave the docs, accept the Fail on macOS. Recommendation: (a), and run 3.7c on Linux (it's cheap there with the same `mkdir`). The code comment explains why macOS has one watch, and that's the better behavior.

### Q7: Should the tree sort numbers naturally?

- **Why it's open:** no case asks about order beyond "folders first". It passes, but it may look wrong to a person: files named with numbers come out in text order.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  many="$(mktemp -d)"
  touch "$many"/f{1..12}.md
  target/release/stede "$many"
  ```
  1. Look at the tree.
- **You'll see:** `f1.md`, `f10.md`, `f11.md`, `f12.md`, `f2.md`, `f3.md`, …
- **Expected, by the plan or guide:** neither says. Finder, VS Code and most file managers show `f1`, `f2`, … `f10`.
- **Options:** (a) natural order (digit runs compared as numbers), case-insensitive, as Finder does; (b) keep text order, which matches `ls`. Recommendation: (a). Notes like `chapter-2.md` and `chapter-10.md` are common in writing folders, the main use of STEDE.md. It's a small, contained change in the tree's sort.

## Section 4: The raw pane

**Summary:** 10 cases: 9 Pass, 1 Fail. 4.5 fails as F4 predicted: the long line wraps at the exact cell, not by words (Q2); its other two checks pass. Two new minor findings: the `> [!NOTE]` and `> [!WARNING]` lines aren't colored as quotes (F8), and the pane's "can't open" message is cut off at the pane edge rather than wrapped (F9). How the colors read in a real terminal is left to a person.

| Case | Result | What was checked |
| --- | --- | --- |
| 4.1 | Pass, see F8 | `tour.md` at 150x70, so every line shows: line numbers in `ui.linenr` `#3b4261`; front matter and the HTML line in `md.meta` `#737aa2`; headings in `md.heading` `#7aa2f7`, bold; fenced and indented code in `md.code` `#9ece6a`; quotes in `md.quote` `#bb9af7`; the rule and the table in `md.rule` `#565f89`; paragraphs, lists, tasks and the footnote line uncolored. But lines 37 and 40, `> [!NOTE]` and `> [!WARNING]`, are uncolored while the lines under them are quote-colored (F8) |
| 4.2 | Pass | `<leader>n`: the numbers go and line 8 rewraps to the full width (`…inline code` / `` `, a [link]… ``); again: they come back and it rewraps to `inline c` / `ode` |
| 4.3 | Pass | `long.md`, 35 text rows: 60 single `j` each move exactly one row (compared row by row), `k` one back. `<C-d>` and `<C-u>` move 17 rows, `<C-f>` and `<C-b>` 35 (a full page), `PageDown`/`PageUp` match `<C-f>`/`<C-b>`. `G` puts `249 The last line.` on the bottom row with no empty rows; `j` past it changes nothing; `gg` goes back to line 1. `tour.md`: `G` shows lines 21–55, the last on the bottom row |
| 4.4 | Pass | `tour.md`: `5j` → line 6 at the top, `3k` → line 3, `20G` → line 20, `1G` → line 1, `50G` → line 21 (the last page, as allowed), `3gg` → line 3 |
| 4.5 | Fail | `long.md`, two clean starts: line 5 wraps onto many rows and `j` moves one row at a time through it (60 steps checked), and only its first row has a number (5 numbered rows of 35). But it wraps at the exact cell, not by words: `…word20 word2` / `1 word22 …`. F4, Q2 |
| 4.6 | Pass | `wide.md` at 150, 101, 87, 61, 47 and 46 columns: CJK and emoji take two cells (the pane borders stay at the same column on every row, counting East Asian Wide as two), and none splits: where one wouldn't fit, the row ends a cell short (`ままで ` / `す。`). Tabs are spaces in both panes, in prose, the table cell and the code block; no tab character in the capture. Nothing crosses a border |
| 4.7 | Pass | Scrolled to line 20; the file changed in place, then twice by write-and-rename (as most editors save): each change shown after 0.45 s with line 20 still at the top. With 4 lines inserted above the view, line 20 stays at the top, so the content shifts by 4 (the place kept is the line number, as Vim's `:e` does) |
| 4.8 | Pass, see F9 | A 21,000,000-byte file, opened directly and from the tree: both panes say `can't open big.md: too large to open (20.1 MiB; the limit is 20 MiB)` within 0.75 s; keys still answer, and switching to `tour.md` and back works. With the tree open the message is cut at the pane edge (F9) |
| 4.9 | Pass | `/bin/ls`: `can't open ls: it looks like a binary file` in both panes |
| 4.10 | Pass | A one-line file with no final newline, a one-line file with one, and an empty file: each shows (the empty one as line `1`), and `j`, `G`, `k`, `gg`, `<C-d>`, `<C-f>`, `/x`, `n`, `N` give no panic (`pattern not found: x`) |

**Open questions:** none (4.5 is Q2)

## Section 5: The rendered pane

**Summary:** 9 cases: 7 Pass, 1 Pass (functional) (5.1: whether headings "stand out" is a person's call), 1 Fail. 5.5 fails because the Note and Warning labels (and their bars) are the same color, `#7aa2f7`, in both built-in themes; the guide also says the bar is `md.quote`, which it isn't (F10, F11, Q8). In 5.6, before the table falls back to plain rows, its cells break words, even `42` into `4` / `2` (Q9). Front matter wrapping is F5.

| Case | Result | What was checked |
| --- | --- | --- |
| 5.1 | Pass (functional) | Headings in `md.heading` `#7aa2f7`, bold and underlined, each with a rule under it (`━` level 1, `─` level 2; see Q3). Emphasis italic, strong bold, strikethrough struck, inline code `md.code` green, links and the autolink as their text only, accent and underlined. `tour.md` has no level 3–6 heading, so those weren't seen. Whether they stand out is left to a person |
| 5.2 | Pass | `•` bullets and `1.`, `2.` numbers in the accent color; `Nested two` indented 2 and the ordered items 4. In a made-up file at 50 columns, wrapped rows of a bullet, a nested bullet, an ordered item and a task line up under the item's text, not its marker |
| 5.3 | Pass | `☑ A done task`, `☐ A task to do` |
| 5.4 | Pass | Both code blocks on a `md.code.bg` `#1f2335` band the pane's full width; the fenced one has `rust` on its first band row in `ui.dim`-like `#737aa2`; the tab before `println!` is 4 spaces. At narrow widths code wraps at the cell, which is expected for code |
| 5.5 | Fail | Bars on the left: the plain quote's is `md.quote` `#bb9af7`; each alert's bar and label use the alert's own color. `Note` and `Warning` are labels on their own row, and the Warning alert's first row is `│ • an alert`, bullet kept. But `Note` and `Warning` (and their bars) are both `#7aa2f7`: Note uses `ui.accent`, Warning `md.heading`, and the dark theme sets both to `#7aa2f7` (the light theme both to `#2e5ab8`). **Verified** in `alert_color` (`crates/stede-tui/src/rendered.rs`) and `theme.rs`. Same on a second clean start. F10, F11, Q8 |
| 5.6 | Pass, see Q9 | With the tree folded, `G` in Rendered at 150, 120, 90, 70, 56, 46, 40, 34, 28 and 22 columns. At 150 the columns are aligned (`b` centered, `c` and `42` right-aligned, header bold), borders in `md.rule`. From 120 down the long cell wraps by words; borders stay straight at every width. At 56 and below, short cells break mid-word (`Cente` / `r`, `co` / `de`, and at 34 `4` / `2`). At 28 and 22 it falls back to plain rows (`Left \| Center \| Right`, `a \| b \| c`) |
| 5.7 | Pass | `wide.md`'s table at 150, 100, 70, 56, 50, 46, 40, 36, 33 and 31 columns: on every row the table's verticals sit at the same display columns (one distinct set per width, counting CJK and emoji as two). Below 40, CJK cells wrap a character at a time (`説` / `明`) with the borders still straight |
| 5.8 | Pass | The rule is a row of `─` across the whole pane in `md.rule`; `<div>Raw HTML is shown quietly.</div>` in `md.meta` `#737aa2`; the footnote last, as `[^1] The footnote's text.` with the label in `md.meta`. The reference in the paragraph also shows as `[^1]` |
| 5.9 | Pass | `title: …` and `tags: …` in `md.meta`, as two plain rows: no heading style, no rule. See F5 for how it wraps |

**Open questions:** Q8, Q9

### Q8: Should each alert kind have its own color?

- **Why it's open:** the plan wants each alert's label "in its own color", and Note and Warning come out identical in both built-in themes, because the kinds borrow other slots (`ui.accent`, `md.heading`, `md.code`, `md.quote`) that happen to match. The guide says the alerts' bar is `md.quote`; it's the alert's own color.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  target/release/stede docs/ux-test/fixtures/tour.md
  ```
  1. Press `<C-l>` to focus Rendered, then `G`.
  2. Compare the `Note` and `Warning` labels and their bars with the plain quote above them.
- **You'll see:** `│ Note` and `│ Warning`, bar and label in the same blue; the plain quote's bar is purple.
- **Expected, by the plan or guide:** 5.5: "Each alert has its label (Note, Warning) in its own color". The guide's slot table: `md.quote` colors "the alerts' bar", `ui.accent` Note labels, `md.heading` Warning and Caution labels.
- **Options:** (a) add five slots, `md.alert.note`, `.tip`, `.important`, `.warning`, `.caution`, with distinct defaults in each theme (GitHub's blue, green, purple, orange, red); (b) keep borrowing slots but pick ones that differ, such as Warning on `search.current` orange; (c) leave the colors and change 5.5 to ask only for the label. Recommendation: (a). A warning that looks like a note defeats the point of alerts, and borrowed slots will keep colliding whenever a user changes one. Whichever it is, fix the guide's `md.quote` row to match.

### Q9: Should a table fall back to plain rows before it breaks words in cells?

- **Why it's open:** 5.6 passes as written (cells wrap, borders stay straight, and it does fall back), but between 56 and 30 columns the table splits words and numbers inside cells, which may be the "breaking" the case means.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  target/release/stede docs/ux-test/fixtures/tour.md
  ```
  1. In a window 34 columns wide, press `<C-l>` and then `G`.
  2. Widen the window to 56 columns, press `G` again; then narrow it to 28 and press `G`.
- **You'll see:** at 34, `42` split over two rows (`4` / `2`) and `code` as `co` / `de`; at 56, `Center` as `Cente` / `r`; at 28, plain rows.
- **Expected, by the plan or guide:** 5.6: "cells wrap; when it can't fit, the table falls back to plain rows rather than breaking". The guide doesn't say.
- **Options:** (a) fall back as soon as any column would have to break a word, with a floor (say 12 cells) so one long URL doesn't force plain rows at any width; (b) keep it as is: borders are straight and nothing overflows; (c) let a column with long words take room from the others before breaking. Recommendation: (a). A number cut in two reads as two values, which is worse than plain rows.

## Section 6: Scroll sync

**Summary:** 8 cases: 6 Pass, 1 Pass (functional), 1 Fail. 6.7 fails inside a long wrapped line: after a resize both panes stay in step with each other but move to a different place in the paragraph (`word312` at 150 columns, `word202` at 100); on unwrapped lines the place holds (F12). How smooth 6.3 looks is left to a person.

| Case | Result | What was checked |
| --- | --- | --- |
| 6.1 | Pass | `tour.md`, 60 single `j` in Raw, reading the first non-blank row of each pane after each: the rendered pane shows the same block as Raw's top line (front matter, the heading, the paragraph row by row, each list item, each task, `Code`) until Raw reaches its last page at line 21; from there both are at their ends |
| 6.2 | Pass | Focus on Rendered, 26 `j`, 3 `k`, `<C-d>`, `<C-u>`: Raw's top line follows block by block (`3 tags`, `6 # The GFM tour`, `8 A paragraph…` and its wrapped rows, `10 ## Lists`, each item…) |
| 6.3 | Pass (functional) | `long.md`, 60 `j` through the long paragraph from each pane, reading the first word on each pane's top row: the leading pane moves about 9 words (one row) a step, and the other follows by one row per step too, apart from one hold (0) or one double step (17 words) every ~20 steps where the two panes' row counts drift apart. Raw has more rows for the paragraph than Rendered because it wraps at the cell (F4); word wrapping in Raw would bring the counts closer. Smoothness is left to a person |
| 6.4 | Pass | `G` then `gg` from each pane in `tour.md`, `long.md` and `wide.md`: after `G` both panes show their last row (`55 [^1]: …` and `[^1] The footnote's text.`; `249 The last line.` and `The last line.`), after `gg` both their first. Also at 70 columns, where Rendered is much taller than Raw (the table wraps) |
| 6.5 | Pass | At 150x12, Rendered scrolled until the table's top border is its first row, then `Enter`: Raw shows line 46 (`\| Left \| Center \| Right \|`) at its top and takes focus. With Raw folded, `Enter` opens it at line 46 too; Rendered then sits one row higher (a blank row above the table). In `long.md`, `Enter` with Rendered at `word237` puts Raw at line 5, the paragraph's first row |
| 6.6 | Pass | Raw folded, eight `<C-d>` in Rendered, Raw opened: Raw's top is line 51 (`Line 23 of the filler…`), which is Rendered's first text row; the page is full. After `G`, fold and open: Raw shows 215–249, the last page full, not past the end. Same in `tour.md` (21–55) |
| 6.7 | Fail | `long.md` at line 120 (filler lines): at 100x30, 60x20, 150x38, 200x50 and back, Raw keeps line 120 at its top and Rendered `Line 58…` on its first text row, every time (twice). But 40 `j` into the long paragraph (Raw's top row starts at `word312`, Rendered's at `word300`), resizing to 100x30 moves both to `word202`, and 60x20 to about `word115`; back at 150x38 they return to `word312`. Same with Rendered focused (`word329` → `word226`), on two clean starts. F12 |
| 6.8 | Pass | The short note: both panes start at the top (`1 # A`, `A`); after `j`, `jjj`, `G` in Raw and `jj`, `G` in Rendered, both still show their first rows: nothing scrolls, and Rendered isn't sent to its bottom |

**Open questions:** none

## Section 7: Search

**Summary:** 14 cases: 12 Pass, 2 Fail. 7.7 fails when the plain-text fallback finds nothing: the status line says only `pattern not found: (x`, with no word about the regex (F13). 7.2 fails (changed on review): a match near the end of `tour.md` (the `## Code` heading) is at Raw's top but off screen in Rendered, because Rendered jumps to its own last page when Raw is on its last page (Q10). The section was run before the machine slept and run again after it from a clean start; the results matched.

| Case | Result | What was checked |
| --- | --- | --- |
| 7.1 | Pass | `/code` typed a key at a time: the status line shows `/`, `/c` … `/code` with a reverse-video cursor cell after the text. After each key the `search.match` (`#3d59a1`) highlights change; at `/code` they cover all 7 visible pieces in both panes (`inline code`, both `Code` headings, `indented code block`). In Raw, `inline code` is lit in two pieces, `c` / `ode`, because of F4 |
| 7.2 | Fail | `Enter`: `[1/4]`, Raw's top line is 8 (the first match), the current match in `search.current` (`#ff9e64`) in both panes. `n` ×3: `[2/4]`, `[3/4]`, `[4/4]`; `n` again: `[1/4]  search hit the end, continuing at the top`; `N`: `[4/4]  search hit the top, continuing at the end`. At `[2/4]` Raw shows `22 ## Code` on its second row, but Rendered starts at `rust`, so the lit `Code` heading is above its view (Q10) |
| 7.3 | Pass | From line 21, `?list` `Enter`: `[1/2]` at `## Lists` (line 10); `n`: `[2/2]  search hit the top, continuing at the end`, so `n` goes backward; `N` goes forward |
| 7.4 | Pass | `/list` `Enter`, then `/code` (the `code` highlights show) and `Esc`: the status line goes back to `[1/2]`, the top line stays 10, and the highlight capture matches the one taken before `/code` exactly |
| 7.5 | Pass | `/` `Enter` after `/code`: `[2/4]`, then `[3/4]`; `?` `Enter` repeats it backward. With no search yet: `no search yet: / to start one` |
| 7.6 | Pass | `/Code`: `[1/1]`, only the heading lit; `/code`: 4 matches |
| 7.7 | Fail | In `tour.md` (no `(x` in it), `/(x` `Enter` says `pattern not found: (x`, with no note that it was searched as plain text; same on two clean starts and after the sleep. In a file that has `(x`, it lights both matches and says `[1/2]  not a valid regex: searched as plain text`. F13 |
| 7.8 | Pass | `pattern not found: nothing-here`; no highlights |
| 7.9 | Pass | `<leader>h`: highlights 7 → 0, the count leaves the status line; `n`: `[2/4]` and 5 highlights back |
| 7.10 | Pass | `long.md`, `/needle` `Enter` `n`: `[2/2]`, Raw's top row has the lit `needle` near the end of line 5 (that row starts `ord1499`, F4), and Rendered's top row has it lit too |
| 7.11 | Pass | `wide.md`, `/東京`: lit in Raw line 11 and in the rendered table cell while typing and after `Enter` (`[1/1]`); all pane borders and table verticals at their columns |
| 7.12 | Pass | `long.md`, `/filler` `Enter` (`[1/120]`, line 7), `120G`, `n`: `[58/120]` at line 121, the next match after the view, not `[2/120]`. After `G` (top line 215), `n` gives `[105/120]`, the match on the top line |
| 7.13 | Pass | From Rendered: `/code` shows the same 7 highlights; `Enter` `[1/4]` with the same Raw top line; `n`, `N`, wrap messages, `?list`, `Esc` and `<leader>h` the same as from Raw; focus stays on Rendered |
| 7.14 | Pass | Keys sent in one burst: `word14999` + 2×`Backspace` + `9` shows `/word1499`; `<C-u>` gives `/`; `needlx`, `Backspace`, `e`, 2×`<C-h>`, `le` gives `/needle` with its 2 matches lit; 200 letters then `<C-u>` then `word1500` gives `/word1500`, and `Enter` finds it `[1/1]` |

**Open questions:** Q10

### Q10: When Raw is on its last page, should Rendered still show the block at Raw's top?

- **Why it's open:** to meet 6.4 (both panes reach their ends together), Rendered jumps to its own last page whenever Raw is on its last page. Rendered is taller (rules under headings, table borders), so the two tops then differ by a few rows, and a search match near the end can be on screen in Raw only. Fixing it means choosing which rule wins.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  target/release/stede docs/ux-test/fixtures/tour.md
  ```
  1. In a 150x38 window, type `/code` and press `Enter`, then `n`.
- **You'll see:** `[2/4]`. Raw shows `21` and `22 ## Code` (lit) at its top. Rendered starts at `rust`: the lit `Code` heading and its rule are just above its view.
- **Expected, by the plan or guide:** 7.2: "the rendered pane follows". 6.1: "The rendered pane keeps the same block at its top". 6.4: both panes reach their ends together. The guide: "matches light up in both panes".
- **Options:** (a) when a search moves the view, make sure the current match is on screen in both panes, even if Rendered then isn't on its last page; (b) blend over the last page: Rendered moves from "same top block" to "its own end" in proportion as Raw nears its end, so the drift is spread out rather than a jump; (c) leave it. Recommendation: (a) now, since a match you can't see in one pane is the visible symptom, and (b) if 6.1 near the end bothers the owner in use.

## Section 8: Keys, the cheat sheet and windows

**Summary:** 7 cases run, all Pass; 8.7 is Blocked here. The cheat sheet lists all 70 bindings in six sections, each with a description; window keys alone work while it's open; the `<C-w>` timeout fires at 1.03 s. `F1` or `<leader>?` pressed on the open cheat sheet closes it rather than opening another, which the guide doesn't say (noted, not a finding). How keys arrive from a real terminal isn't tested: tmux injects them.

| Case | Result | What was checked |
| --- | --- | --- |
| 8.1 | Pass | `<leader>?` and `F1` each open `Keys` with an accent border and `<Esc> to close` in its footer. Read whole by scrolling: 77 rows, 70 bindings (recounted on review) under `Normal (all panes)`, `Normal (Raw pane)`, `Normal (Rendered pane)`, `Normal (Files pane)`, `In modals`, `In output modals`, each with keys, action and a description. 54 `j` scroll it one row at a time to its end and then stop; `k`, `↑`, `↓` move one row; `Esc` closes it. A second `F1` or `<leader>?` on the open sheet closes it |
| 8.1b | Pass | With the sheet open, `ZZ`: still running, sheet open; `<C-l>`: status `<C-l> is not bound`, focus still on Raw. After `Esc`, the panes are as before |
| 8.2 | Pass | Status line `<C-w>` at once; `<C-w> is not bound` at 1.03 s |
| 8.3 | Pass | `3`: status shows `3`; `Esc` clears it; `j` then moves one line (top line 1 → 2), while `3j` moves three. (Sent as separate tmux calls: `Esc` and `j` in one call arrive as `<A-j>`, a harness effect) |
| 8.4 | Pass | `x`: `x is not bound` |
| 8.5 | Pass | Sheet open, `<C-c>`: no window left. With two windows stacked (problems window and the sheet over it) `<C-c>` closes both; see 9.6 |
| 8.6 | Pass | Before any window: `<leader>o` says `no output to reopen`. Sheet opened, scrolled 5 rows, `Esc`, `<leader>o`: the sheet is back, at the same scroll |
| 8.7 | Blocked | Needs Windows Terminal under WSL; this host is macOS. The tmux-in-a-real-terminal part is in `usability.md`. Inside this run's tmux, `<C-h>`, `<C-l>`, `<C-d>`, `<C-u>`, `F1` and `Esc` all worked (sections 2, 4, 8), but tmux's `send-keys` doesn't show how a terminal encodes them |

**Open questions:** none

## Section 9: Configuration

**Summary:** 11 cases: 10 Pass, 1 Pass (functional) (9.11: the colors downgrade as they should, but in 16 colors code, line numbers, borders and front matter all become the same gray; readability is a person's call, Q11). Every change applied on save without a restart. The problems window cuts long paths at its edge, which here hid the file name (F14).

| Case | Result | What was checked |
| --- | --- | --- |
| 9.1 | Pass | `[theme] name = "light"` saved while open: the light values appear (accent `#2e5ab8`, border `#a8aecb`, meta `#6172b0`) at the first capture after the write. The theme doesn't set a background, so tmux's dark one stays |
| 9.2 | Pass | `"md.heading" = "#ff0000"` (file replaced, so back to dark): `# The GFM tour` in Raw and `The GFM tour` in Rendered are `#ff0000`, still bold, and underlined in Rendered |
| 9.3 | Pass | `leader = ","`: `,?` opens the cheat sheet, which now lists `,?`, `,c` and so on; `Space` then `?` doesn't open it (the `?` starts a backward search) |
| 9.4 | Pass | `[keys.raw] "J" = "view.half_down"`: `J` in Raw moves from line 1 to line 16 (17 rows); in Rendered `J is not bound`; the cheat sheet lists `J  view.half_down  Scroll down half a page` under `Normal (Raw pane)` only |
| 9.5 | Pass | `[keys.search] "<C-c>" = "search.cancel"`: `/abc` then `<C-c>` returns the status line to ` NORMAL   tour.md`, twice |
| 9.6 | Pass, see F14 | `[ui] tree_sid = "left"` and `[keys] timeout_ms = 5` (plus a valid heading color): on save a `Config problems` window opens with the file's path, `2: ui.tree_sid: unknown key` and `5: keys.timeout_ms: must be 100 to 10000`; the heading turns red, so the rest applied. The path is cut at the window's edge (F14) |
| 9.7 | Pass | Fixed file saved: no window, the tree strip moves to the left, and `<leader>c` says `no config problems` |
| 9.8 | Pass | `[ui] animation = true`: status `1 config setting(s) not built yet: <Space>c to see them`, and `<leader>c` shows `note: 2: ui.animation: not built yet; this setting does nothing for now`. Not an error (twice, and at start) |
| 9.9 | Pass | `flavor = "commonmark"`: the table is one paragraph of pipes and the tasks are bullets reading `[x]` and `[ ]`; the footnote shows as text. Emptying the file brings the table back |
| 9.10 | Pass | A user config under an `XDG_CONFIG_HOME` of the agent's own with `[ui` (bad TOML): starts, opens `Config problems` with `1: not valid TOML: unclosed table, expected ]`, status `1 config error(s): <Space>c to see them again`; `Esc` closes it and `<leader>c` brings it back. A valid file with `tree_side = "middle"` and `name = "light"`: the bad value is reported (`expected left or right`) and the light theme applies. With the problems window open, `F1` stacks the sheet over it, `Esc` leaves the problems window, and `<C-c>` closes both (8.5) |
| 9.11 | Pass (functional) | `TERM=xterm-256color COLORTERM=`: no truecolor sequences, only 256-color ones (accent 111, border 239, code 149, meta 67). `TERM=xterm COLORTERM=`: only the 16 ANSI colors (accent 12, border and line numbers 8, quote 7, status badge 0 on 12). But in 16 colors `md.code` (`#9ece6a`), `md.meta`, `md.rule`, `ui.border` and `ui.linenr` all map to 8 (gray), and the code band is 8 on 0, so code looks like front matter and line numbers. Readability is left to a person; Q11 |

**Open questions:** Q11

### Q11: Should the 16-color fallback keep hues apart rather than take the nearest color?

- **Why it's open:** 9.11 asks only that colors downgrade and "stay readable". They do downgrade, but by nearest distance the muted Tokyo Night colors mostly land on gray, so the distinctions the theme draws are lost. Whether it's readable enough is a judgement, and the fix is a design choice.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  TERM=xterm COLORTERM= target/release/stede docs/ux-test/fixtures/tour.md
  ```
  1. Look at line 8's `inline code`, the code block at lines 24–28, the front matter and the line numbers, in both panes.
- **You'll see:** all in the same gray (ANSI 8); the code band is gray on black. Headings and the focused border are bright blue (12); quotes white (7).
- **Expected, by the plan or guide:** 9.11: "Colors downgrade to 256 and 16 colors but stay readable". The guide: colors "are shown as the nearest of 256 or 16".
- **Options:** (a) give each built-in theme an explicit 16-color mapping per slot (code green 2, quote magenta 5, meta and rules 8, and so on), used instead of the nearest match; (b) match by hue first and lightness second, for user colors too; (c) leave it: 16-color terminals are rare. Recommendation: (a) for the built-in themes, keeping nearest-match for user-set colors. It's a table per theme, and the Linux console and plain `xterm` are where a person has the least else to go on.

## Retest, 2026-11-29 (a6edfb6)

- **Build:** `a6edfb6` (main after #19–#22, on branch `phase-1/retest`), `cargo build --locked --release -p stede-tui`, `stede 0.0.1`. No uncommitted code changes; the only file changed in the tree is this one
- **Agent run (`ux-tester`):** tmux 3.8 on a private server (`-L stede-uxtest -f /dev/null`, `escape-time 10`), 150x38 unless a case says otherwise, `COLORTERM=truecolor`, `XDG_CONFIG_HOME` set to a folder of the agent's own. Cases that create, edit or configure files, and every exploratory check, ran on a copy of the fixtures (or of the repo's docs) with `git init` run in it. Colors read with `capture-pane -e` and compared with `crates/stede-core/src/theme.rs`. The screen is polled every 0.05 s, so times are upper bounds
- **Cases rerun:** 1.1, 1.4, 2.1, 2.6, 3.1, 3.2, 3.8, sections 4–7, 8.1, 9.2, 9.6, 9.9, 9.10, 9.11. 3.7c (now Linux only) wasn't run
- **Comparison build:** for one behavior (F17), `dd971a0` was built from `git archive` into the scratch folder and run the same way

**Summary:** 54 cases rerun: 49 Pass, 4 Pass (functional) (3.8, 5.1, 6.3 and 9.11, each leaving a judgement to a person), 1 Fail (6.7, only with Rendered leading: a resize inside a long paragraph moves its top text a few rows, F18). Of the first run's six fails, 4.5, 5.5, 7.2 and 7.7 now pass, and 6.7 passes with Raw leading; 3.7c moved to Linux. Every finding retested is fixed (F12 in large part), and the accepted behavior for Q2–Q4 and Q7–Q11 is what happens; the Q6 docs match `deep_walk`. New: F16 (Raw splits emoji sequences across rows), F17 (`Enter` in Rendered loses the reading place in a long block, a regression from `dd971a0`), F18 and F19 (an alert marker match isn't shown as current in Rendered), all Minor; and two questions, Q12 (CJK words in narrow tables) and Q13 (where Rendered should be after `Enter`). The resize, fold, line-number and zoom changes gave back the exact screen in all 72 combinations tried, and about 600 search jumps showed the current match in both panes apart from the cases the guide or the known split-row limit explain, and F19.

### Main session's review of the retest

- Reproduced F17 and F19 in a separate tmux harness. F17 was a regression from a review fix in #20; both are fixed in the pull request that records this retest, and rechecked the same way, with a test for each. The verdicts below are for `a6edfb6`, before those two fixes.
- **F17's fix** is Q13's option (b) with one difference: `Enter` leaves Rendered where it is, as `dd971a0` did, but Raw doesn't take over as leader. Until a scroll or a search brings them together, neither follows the other: each keeps its own place through resizes, folds and saves that don't change the file, so going back restores both. An edit to the file, or `gg` or `G`, brings them together.
- **Left for the owner:** F16 (emoji sequences split in Raw; fixing it means wrapping by grapheme cluster, likely with a new dependency), F18 (Rendered's place is only close after a resize, within about a row), Q12, and whether to go further than (b) on Q13.
- The other rerun cases and the exploration weren't repeated by the main session.

### Section 1: Starting

**Summary:** 2 cases, both Pass. A folder now opens with the tree focused (Q4 accepted behavior holds), and `--help` describes `--version` (F1 fixed).

| Case | Result | What was checked |
| --- | --- | --- |
| 1.1 | Pass | Raw, Rendered and `Files: fixtures` left to right. Only the tree has the accent border (`#7aa2f7`, title bold); Raw and Rendered are `#3b4261`, and both say `No file open: pick one in the file tree`. The selection on `▸ guides/` is reverse video (focused); `j` moves it to `long.md`, `l` opens it with focus kept in the tree |
| 1.4 | Pass | Without a TTY and in tmux: `--help` prints usage with `-V, --version  Show the version`, exit 0; `--version` and `-V` print `stede 0.0.1`, exit 0; `alternate_on` 0 and cursor shown after each |

**Open questions:** none

### Section 2: The panes and the layout

**Summary:** 2 cases, both Pass. Focus starts on the tree for a folder now, so 2.1 starts from there. Text rewraps by words at each width in both panes, front matter included (F5 fixed). How narrow layouts look in a real terminal is left to a person.

| Case | Result | What was checked |
| --- | --- | --- |
| 2.1 | Pass | Folder open, focus on Files. `<C-h>` ×3: Rendered, Raw, then stays on Raw; `<C-l>` ×3: Rendered, Files, stays. `<C-w>h` ×2 and `<C-w>l` ×2 the same. Each time only the focused pane's border is `#7aa2f7` with a bold title |
| 2.6 | Pass | `tour.md`: 150x38 → 80x38 → 40x20 → 20x10 → 20x5 → 12x4 → 5x3 → 1x1 → 150x5 → 150x38 (size confirmed with `#{window_width}x#{window_height}` each time). No crash, whole boxes at every size. Both panes wrap by words: at 40x20 Raw breaks `2 title: The GFM` / `tour` and Rendered `title: The GFM` / `tour`, `tags: [test,` / `reader]` (F5 fixed); only words wider than the pane split (`~~strikethroug` / `h~~`). Back at 150x38 the screen matches the first capture exactly |

**Open questions:** none

### Section 3: The file tree

**Summary:** 3 cases: 2 Pass, 1 Pass (functional) (3.8: whether scrolling looks smooth is left to a person). The tree sorts numbers by value (F7 fixed; Q7's accepted behavior holds).

| Case | Result | What was checked |
| --- | --- | --- |
| 3.1 | Pass | Fixture copy: `guides/`, then `long.md`, `notes.txt`, `tour.md`, `wide.md`; no `ignored.md`, `.hidden.md`, `.gitignore` or `.git`. A folder of mixed names: `d2/`, `D3/`, `d10/` first; then `a001`, `a01`, `a1`, `b9`, `b09x`, `chapter-2`, `Chapter-3`, `chapter-10`, `f 2`, `f1` … `f9`, `f10` … `f12`, `v1.9`, `v1.10`, `x1`, then a name with a 23-digit number (no crash). Case is ignored (`Chapter-3` between `chapter-2` and `chapter-10`) |
| 3.2 | Pass | 5,000 files: `G` selects `f5000.md` on the last row, `gg` `f1.md`; 300 `j` sent at once land on `f301.md` on the bottom row within 0.43 s; `↑` ×2, `↓`, `k` move one each. Selection is reverse video |
| 3.8 | Pass (functional) | `f1.md` … `f3.md` drawn at the first poll after start; keys answer as in 3.2, and the order is `f1`, `f2`, `f3`, … `f4998`, `f4999`, `f5000`. Smoothness is left to a person |

**Open questions:** none

### Section 4: The raw pane

**Summary:** 10 cases, all Pass. The raw pane wraps by words (F4 fixed, 4.5 now passes), alert marker lines are quote-colored (F8 fixed), and the "can't open" message wraps (F9 fixed). Exploring the new wrapping turned up one new minor finding: Raw breaks rows inside emoji sequences, splitting a skin-tone emoji or a family emoji over two rows (F16). How the colors read in a real terminal is left to a person.

| Case | Result | What was checked |
| --- | --- | --- |
| 4.1 | Pass | `tour.md` at 150x70, colors per line: line numbers `#3b4261`; front matter and the HTML line `#737aa2`; headings `#7aa2f7` bold; both code blocks `#9ece6a`; lines 34–35 and 37–42 `#bb9af7`, now including `> [!NOTE]` and `> [!WARNING]` (F8 fixed); table and rule `#565f89`; paragraphs, lists, tasks and the footnote uncolored |
| 4.2 | Pass | `long.md`: `<leader>n` drops the numbers and line 5 rewraps to the wider text (`… word11` / `word12 … word21` / `word22 …`, against `… word11` / `word12 … word20` with numbers); again brings back the numbers and the first layout |
| 4.3 | Pass | `long.md`, 35 text rows: 60 single `j` each move exactly one row (row 3 becomes row 2, every time), 5 `k` one back. `<C-d>`/`<C-u>` shift 17 rows; `<C-f>`, `<C-b>`, `PageDown`, `PageUp` give the same screen as `35j`/`35k`. `G` puts `249 The last line.` on the bottom row; `gg` back to line 1 |
| 4.4 | Pass | `tour.md`: `5j` → line 6 at the top, `3k` → 3, `20G` → 20, `1G` → 1, `50G` → 21 (the last page), `3gg` → 3 |
| 4.5 | Pass | `long.md`'s line 5 read whole in a 300-row window at 150, 97, 61, 40 and 30 columns: every row breaks between words (the words on the rows, in order, equal the source's), no row starts with a space, the rows fill to 60–67 of 68 cells at 150, and only the first row has a number. 60 `j` move one row each (4.3). F4 and Q2 fixed |
| 4.6 | Pass | `wide.md` at 150, 101, 87, 61, 47, 46 and 33 columns: every row is exactly the window's width counting CJK and emoji as two, and pane borders and table verticals keep their columns on every row. No CJK character splits; Raw breaks beside them (`ままで` / `す。`). Tabs are spaces in both panes, in prose, the table cell and the code block. See F16 for emoji sequences, which the fixture doesn't have |
| 4.7 | Pass | `tour.md` scrolled 19 rows (line 18 at the top): an in-place edit, then a write-and-rename, then restoring the file; each reload shown within 0.24 s with line 18 still at the top |
| 4.8 | Pass | A 21,000,000-byte file, opened directly and from the tree: both panes say `can't open big.md: too large to open (20.1 MiB; the limit is 20 MiB)`; with the tree open it wraps onto a second row, `is 20 MiB)` (F9 fixed). Opening other files from the tree afterwards works |
| 4.9 | Pass | `/bin/ls`: `can't open ls: it looks like a binary file` in both panes |
| 4.10 | Pass | One line without and with a final newline, and an empty file (shown as line `1`): `j`, `G`, `k`, `gg`, `<C-d>`, `<C-f>`, `<C-u>`, `<C-b>`, `/x`, `n`, `N`, then `ZZ` exit 0; `pattern not found: x` |

**Exploring the wrapping.** A file of long paths, a 86-letter word, accented and combining letters, emoji (simple, skin-tone, family, flags), mixed CJK and English, tabs, trailing spaces and runs of spaces, at 150, 100, 70, 50 and 36 columns. Paths and long words split by cells only when wider than the pane; accents and combining marks never split and keep the borders straight; CJK and English mix cleanly; trailing spaces hang. A run of several spaces between words can start the next Raw row with spaces (`internal     spaces     that` / `  might`), as Vim's `linebreak` does; not a finding. The one fault is F16: in Raw, `👍🏽`×20 at 61 columns wraps as `👍🏽👍🏽👍🏽👍🏽👍🏽👍🏽👍` / `🏽👍🏽…`, and `👨‍👩‍👧`×10 as `…👨‍` / `👩‍👧…`, rows end half empty, and the rows with a split sequence are one or two cells short, so the pane's right border moves left on those rows. Rendered draws the same lines whole and aligned. tmux gives each of these sequences 2 cells (checked with `printf` and `#{cursor_x}`).

**Open questions:** none

### Section 5: The rendered pane

**Summary:** 9 cases: 8 Pass, 1 Pass (functional) (5.1: whether headings stand out is a person's call). Level 1 and 2 headings have a rule and no underline (Q3), each alert kind has its own color in both themes (F10, F11 and Q8 fixed), and the tour table falls back to plain rows before it would split a word (Q9). One open question: in `wide.md` the table still splits a two-character CJK word (`東京` as `東` / `京`) at one width before it falls back (Q12).

| Case | Result | What was checked |
| --- | --- | --- |
| 5.1 | Pass (functional) | `The GFM tour`, `Lists`, `Code` and the rest in `#7aa2f7` bold, not underlined, with `━` (level 1) or `─` (level 2) under each. Emphasis italic, strong bold, strikethrough struck, `inline code` `#9ece6a`, `link` and the autolink accent and underlined, as their text only. Level 3–6 not in the fixture. Whether they stand out is left to a person |
| 5.2 | Pass | `•` and `1.` markers in the accent color; nesting indents 2 and 4. A test file at 100 columns (Rendered 48 wide): wrapped rows of a bullet, a nested bullet, an ordered item and a task line up under the item's text |
| 5.3 | Pass | `☑ A done task`, `☐ A task to do` |
| 5.4 | Pass | Both code blocks on a `#1f2335` band the pane's width; `rust` in `#737aa2` on the first band row; the tab before `println!` is 4 spaces. Code wraps at the cell at narrow widths (`rende` / `red`), as intended |
| 5.5 | Pass | Bar and label per kind, dark theme: Note `#7aa2f7`, Tip `#9ece6a`, Important `#bb9af7`, Warning `#e0af68`, Caution `#f7768e`; light theme `#2e5ab8`, `#387068`, `#7847bd`, `#8c6c3e`, `#c64343`, matching `theme.rs`. The plain quote's bar is `md.quote` (`#bb9af7`; Important shares that value). The Warning alert's first row keeps its bullet, `│ • an alert`. The guide's slot table now gives alerts `md.alert.*` (F11 fixed) |
| 5.6 | Pass | Tree folded, `G` in Rendered at 150, 120, 90, 70, 56, 50, 46, 40, 34, 28 and 22 columns. From 150 to 70 an aligned table, borders straight at every width, the long cell wrapping between words and no other cell broken (`Center`, `code`, `42` whole). From 56 down, plain rows (`Left \| Center \| Right`). A test table with a 57-character URL stays a table at 100 and 80 columns with the URL split, and falls back at 60 |
| 5.7 | Pass, see Q12 | `wide.md`'s table at 150, 100, 70, 56, 50, 46, 40, 36, 33, 31 and 26 columns (tree open) and 40 to 26 (tree folded): table verticals at the same display columns on every row of each width. At 32 columns with the tree folded the cells split `名前` and `東京` a character a row before the table falls back at 30 (Q12) |
| 5.8 | Pass | The rule `─` across the pane in `md.rule`; the HTML in `md.meta`, now wrapping by words (`<div>Raw HTML is shown` / `quietly.</div>`); the footnote last as `[^1] The footnote's text.`, its wrapped rows indented under the text |
| 5.9 | Pass | `title:` and `tags:` in `md.meta`, two plain rows, no heading style or rule; at 40 columns they wrap by words (2.6) |

**Open questions:** Q12

### Q12: Should a CJK word in a table cell count as a word for the plain-rows fallback?

- **Why it's open:** step 13 made a table fall back to plain rows before it splits a word, because a cut word (`4` / `2`) reads as two values. A run of CJK has no spaces, so the wrapper may break between any two characters, and the table still narrows a column far enough to put `東京` (Tokyo) and `名前` on two rows each. It passes the rule as written, but it's the case Q9 was about.
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  target/release/stede docs/ux-test/fixtures/wide.md
  ```
  1. Make the window 32 columns wide.
  2. Press `<C-l>`, then `G`.
  3. Narrow it to 30 columns and press `G` again.
- **You'll see:** at 32, a table whose first column reads `名` / `前`, `東` / `京`, `🍣`, `tab`, one character a row. At 30, plain rows: `名前 | 説明`, `東京 | 首都`.
- **Expected, by the plan or guide:** 5.6: "when a word of up to 12 cells would have to split, the table falls back to plain rows". The guide and step 13 say nothing about CJK. Step 12 lets Raw break beside a wide character.
- **Options:** (a) inside a table cell, treat a run of CJK of up to 12 cells as one word when deciding to fall back, so `東京` never splits there; (b) keep it: breaking between CJK characters is normal line breaking, and the table falls back two columns later anyway; (c) use proper line-break rules (UAX #14) everywhere. Recommendation: (b) for now, since it's one width step and CJK readers are used to breaks anywhere, but the owner should judge it with a Japanese speaker if CJK tables matter.

### Section 6: Scroll sync

**Summary:** 8 cases: 6 Pass, 1 Pass (functional) (6.3: smoothness is left to a person), 1 Fail. 6.7 fails only when Rendered leads: inside a long paragraph a resize keeps the same share of the block, not the same text, so the top row's words can land a few rows above the view (F18). With Raw leading, the top text holds at every size, and going back restores the screen exactly from either pane (F12 fixed for Raw; much smaller for Rendered). A new regression: `Enter` in Rendered now sends Rendered back to the start of a long block, losing the reading place (F17, Q13).

| Case | Result | What was checked |
| --- | --- | --- |
| 6.1 | Pass | `tour.md`, 24 single `j` in Raw: Rendered shows the same block as Raw's top line (front matter, heading, the paragraph row by row, each item, each task) until Raw reaches its last page at line 21, where both are at their ends, as in the first run |
| 6.2 | Pass | Focus on Rendered, 22 `j`, then `<C-u>` and `<C-d>`: Raw's top line follows block by block (`3 tags`, `6 # The GFM tour`, `8 A paragraph…` and its rows, `10 ## Lists`, each item, `21`) |
| 6.3 | Pass (functional) | `long.md`, 60 `j` through the paragraph from each pane, reading each pane's first word: the leader moves 8–9 words (one row) a step; the follower moves one row a step, with one hold or one double step every ~8 steps, since Rendered's rows are a little wider. Smoothness is left to a person |
| 6.4 | Pass | `G` then `gg` from each pane in `tour.md`, `long.md` and `wide.md`, at 150 and 70 columns: after `G` both panes' last rows are the file's end (`55 [^1]: …` / `[^1] The footnote's text`; `249 The last line.` / `The last line.`), after `gg` both their first. `wide.md` fits on one screen |
| 6.5 | Pass, see F17 | At 150x12, Rendered scrolled until the table's top border is its first row, `Enter`: Raw shows `46 \| Left \| Center \| Right \|` at its top and takes focus. With Raw folded, `Enter` opens it at line 46 too. But in `long.md`, `Enter` with Rendered at `word237` puts Raw at line 5 and moves Rendered back to `word1` (F17) |
| 6.6 | Pass | `long.md`, Raw folded, eight `<C-d>` in Rendered (top `Line 23 of the filler…`), Raw opened: Raw's top is `51 Line 23…`, page full. After `G`, fold and open: Raw shows 215–249, last page full |
| 6.7 | Fail | `long.md`, 40 `j` into the paragraph. Raw leading: at 100x30, 60x20, 200x50 and 40x15 Raw's top row still holds `word294` (it starts at `word292`–`word294`); back at 150x38 the screen matches the first capture exactly. Rendered leading (`word327` at its top): 100x30 → `word340`, 90x30 → `word343`, 200x50 → `word316`, 40x15 → `word312`, so at 100x30 `word327` isn't on screen at all; back at 150x38 it's exact again. Same on a second clean start. F18 |
| 6.8 | Pass | The short note: both panes start at the top; `j`, `jjj`, `G` in Raw and `jj`, `G` in Rendered leave both at their first rows |

**Exploring resize, folds and line numbers.** `architecture.md` and `long.md` (copies), led by each pane, scrolled mid-document (`150j`), near the end (`G`, `5k`) and inside a long block (`40j`); each of a resize to 90x30 and back, `<leader>e`, `<leader>p`, `<leader>r`, `<leader>n` and `<leader>z` twice. All 72 combinations gave back the first screen exactly. During each change, the leading Raw pane's top row kept the text it had (in a wider row it may start earlier), and near the end it kept the last page full instead. A leading Rendered pane kept its text for folds (the text stays in its top row) but drifted in long paragraphs on resize (F18); a table that falls back to plain rows at the new width maps by share too (`│ Native GUI │…` → `Hard \| No`), which is expected.

**Open questions:** Q13

### Q13: After `Enter` in the rendered pane, should Rendered stay where it was?

- **Why it's open:** `Enter` puts the top block's source at Raw's top, and since #20 makes the pane last moved lead, Rendered then follows Raw back to the start of the block. In a short block that's a row or two. In a long paragraph the reader loses their place in the pane they were reading. The build tested first (`dd971a0`) left Rendered where it was (checked with that build). The code does it on purpose: `rendered.jump` in `crates/stede-core/src/app.rs` calls `rendered_follow_raw()` "in step at once, so a later resize has nothing to move" (**verified** by reading it and by the behavior).
- **Reproduce:**
  ```sh
  export XDG_CONFIG_HOME="$(mktemp -d)"
  target/release/stede docs/ux-test/fixtures/long.md
  ```
  1. In a 150x38 window, press `<C-l>`, then `30j`. Note Rendered's first word (`word237`).
  2. Press `Enter`.
- **You'll see:** Raw at `5 word1 word2 …`, focused, and Rendered back at `word1 word2 …`.
- **Expected, by the plan or guide:** 6.5 and the guide: "Show the top block's source in the raw pane, and move focus there". Neither says Rendered moves; 6.7 and the guide's "keeps your place" suggest it shouldn't.
- **Options:** (a) put Raw at the source row that holds Rendered's top text (the text, not the block's start), then let Rendered follow, so both show the same words; (b) leave Rendered where it was and make Raw lead from then on, as `dd971a0` did; (c) keep it: `Enter` means "go to this block". Recommendation: (a). It keeps the reader's place and gives Raw the matching line, which is what `Enter` is for; (b) is the small fix if (a) is too much now.

### Section 7: Search

**Summary:** 14 cases, all Pass. Every jump in 7.2 now shows the current match in both panes, `[2/4]` included (Q10's accepted behavior holds), and the invalid-regex note stays when nothing matches (F13 fixed). Sweeps of about 600 jumps through the repo's docs found one new minor fault: a match on an alert's marker (`[!WARNING]`) lights the alert's label in Rendered as an ordinary match, never as the current one (F19).

| Case | Result | What was checked |
| --- | --- | --- |
| 7.1 | Pass | `/code` a key at a time: the status line shows `/`, `/c` … `/code` with a reverse-video cell after the text, and the lit cells change after each key in both panes (12 cells each at `/code`) |
| 7.2 | Pass | `Enter`: `[1/4]`, the current match (`#ff9e64`) on Raw's top row (`code`, the second row of line 8) and on Rendered's row 2. `n`: `[2/4]` `Code` in both (Q10 fixed), `[3/4]`, `[4/4]` in both, then `[1/4]  search hit the end, continuing at the top`; `N` from `[1/4]`: `[4/4]  search hit the top, continuing at the end`. After every jump both panes have current-match cells |
| 7.3 | Pass | After `G`, `?list` `Enter`: `[1/2]` with `## Lists` at the top; `n`: `[2/2]  search hit the top…` (backward); `N`: forward, `…hit the end…` |
| 7.4 | Pass | `/list` `Enter`, then `/code` (its highlights show) and `Esc`: status back to `[1/2]`, and the `-e` capture is identical to the one before `/code` |
| 7.5 | Pass | With no search: `no search yet: / to start one`. After `/code`: `/` `Enter` gives `[2/4]`, again `[3/4]`; `?` `Enter` goes back to `[2/4]` |
| 7.6 | Pass | `/Code`: `[1/1]`; `/code`: 4 matches |
| 7.7 | Pass | `tour.md`, `/(x` `Enter`: `pattern not found: (x (not a valid regex)` (F13 fixed). A file with `f(x) and g(x)`: `[1/2]  not a valid regex: searched as plain text`, both lit. (A later `n` says only `pattern not found: (x`; the case asks only about the search itself) |
| 7.8 | Pass | `pattern not found: nothing-here`; no highlights |
| 7.9 | Pass | `<leader>h`: highlights 8+8 cells → 0, count gone; `n`: `[2/4]`, highlights back. Also in `architecture.md` after `50j`: `n` finds the next match from the view, lit in both |
| 7.10 | Pass | `long.md`, `/needle` `Enter` `n`: `[2/2]`, the current match on Raw's top row and Rendered's second, in the long line. After resizing to 100x30, 60x20, 200x50 and back, it stays on screen in both, and `n` still works |
| 7.11 | Pass | `wide.md`, `/東京`: lit in both while typing; `Enter` `[1/1]`, current in Raw row 12 and Rendered row 13 (the table cell); every row exactly 150 cells, borders straight |
| 7.12 | Pass | `long.md`, `/filler` `Enter` `[1/120]` at line 7; `120G`, `n`: `[58/120]` at line 121; `G`, `n`: `[105/120]` at line 215 |
| 7.13 | Pass | From Rendered: `/code` lights the same cells; `Enter` `[1/4]` with the same Raw top; `n` ×4, `N`, both wrap messages, `<leader>h`, `?list` with `Esc` the same as from Raw; focus stays on Rendered |
| 7.14 | Pass | In one burst: `/word14999`, 2×`Backspace`, `9` → `/word1499`; `<C-u>` → `/`; `needlx`, `Backspace`, `e`, 2×`<C-h>`, `le` → `/needle`, lit; 200 letters, `<C-u>`, `word1500`, `Enter` → `[1/1]` |

**Exploring the jumps.** After each jump, checked that both reader panes have current-match cells, and looked at every jump where one didn't. `architecture.md`: `/tree-sitter`, `/comrak`, `/crate`, `/Vim`, `/theme`, `/plugin` with `n` and `N`, `/the` with `3n` and `5n`, `/Steel`; `user-guide.md` (long tables): `/the`, `/search`, `` /` `` with `4n`; `phase-1.md`: `/\|`; `tour.md`: `/a` through every block (alerts, table, code, HTML, footnote) and an alternation near the end with `n` and `N` from `G`; `long.md`: `/word1[0-9]{2}\b` with `7n` through the long paragraph. Also with Raw, Rendered or the tree folded, after resizing to 100x30 and 60x25 before searching, and resizing to four sizes after a jump (then `n`). A table cell match (`narrow`, `42`) shows in both panes at 150, 90, 70 and 50 columns, as a table and as plain rows. Every jump showed the current match in both panes, except: matches inside a link's URL or in markup (`` ` ``), which Rendered doesn't draw (as the guide says); the known match split across two Rendered rows (`Stee` / `l + tables plugin` in a code block); and F19.

**F19 detail:** `tour.md`, `/warning` `Enter`: `[1/1]`, Raw shows `> [!WARNING]` as the current match, and Rendered lights its `Warning` label in `search.match`, not `search.current`. With `/note`, at `[2/4]` (the `[!NOTE]` line) Rendered has no current-match cell at all, while its `Note` label is lit as an ordinary match.

**Open questions:** none

### Section 8: Keys, the cheat sheet and windows

**Summary:** 1 case, Pass. The cheat sheet is unchanged from the first run.

| Case | Result | What was checked |
| --- | --- | --- |
| 8.1 | Pass | `<leader>?` and `F1` each open `Keys`, border and title in the accent color, `<Esc> to close` in its footer. Read whole by scrolling: 77 rows, 70 bindings, each with keys, action and description, under `Normal (all panes)`, `Normal (Raw pane)`, `Normal (Rendered pane)`, `Normal (Files pane)`, `In modals`, `In output modals`. 54 `j` scroll it a row at a time to its end, then stop; `k` moves back a row; `Esc` closes it; a second `F1` closes it too |

**Open questions:** none

### Section 9: Configuration

**Summary:** 5 cases: 4 Pass, 1 Pass (functional) (9.11: readability is a person's call). In 16 colors the built-in themes now use their own values, so code, quotes and each alert kind keep distinct hues (F15 fixed; Q11 holds). The problems window leads with the file's folder and name, so a cut path no longer hides it (F14 fixed).

| Case | Result | What was checked |
| --- | --- | --- |
| 9.2 | Pass | `"md.heading" = "#ff0000"` saved while open: `# The GFM tour` and `## Lists` in Raw and `The GFM tour`, `Lists` in Rendered turn `#ff0000`, still bold |
| 9.6 | Pass | `tree_sid = "left"`, `timeout_ms = 5` and a valid `"md.heading" = "#00ff00"`: a `Config problems` window opens within 0.23 s with the heading `.stede/local.toml  in /private/tmp/…` (the path is cut at the window's edge, the name isn't), `2: ui.tree_sid: unknown key`, `5: keys.timeout_ms: must be 100 to 10000`; headings turn `#00ff00`, so the rest applied |
| 9.9 | Pass | `flavor = "commonmark"`: the table is one paragraph of pipes, the tasks are bullets reading `[x]` and `[ ]`, `[!NOTE]` shows as text in a quote, the footnote as `[^1]: …`. Emptying the file brings the table back |
| 9.10 | Pass | A user config with `[ui` under an `XDG_CONFIG_HOME` whose path is over 150 characters: starts, opens `Config problems` headed `stede/config.toml  in /private/tmp/…`, `1: not valid TOML: unclosed table, expected ]`; status `1 config error(s): <Space>c to see them again`; `Esc` closes, `<leader>c` reopens. With `tree_side = "middle"` and `name = "light"`: `2: ui.tree_side: "middle": expected left or right`, and the light theme applies (`#2e5ab8`). `F1` stacks the sheet over it, `Esc` leaves the problems window, `<C-c>` closes both |
| 9.11 | Pass (functional) | `TERM=xterm-256color COLORTERM=`: no truecolor sequences, only 256-color ones (accent 111, border 239, code 149, quote 141, warning 179). `TERM=xterm COLORTERM=`: only the 16 (no `38;2` or 256-only index). Dark: headings, accent and Note 12, code 2 on a band of 0, quotes and the alert source 5, Warning 11, front matter, rules, borders and line numbers 8; search matches 15 on 4, the current 15 on 1. Light (`[theme] name = "light"`, still 16 colors): accent 4, Warning 3, no code band, search 0 on 6 and 0 on 11. All as in `builtin_16` (`crates/stede-tui/src/ui.rs`). Readability is left to a person |

**Open questions:** none

### Findings and questions from the first run

| ID | Now | Evidence |
| --- | --- | --- |
| F1 | Fixed | `--help` lists `-V, --version  Show the version` (1.4) |
| F4, Q2 | Fixed; accepted behavior holds | Q2's steps: `tour.md` line 8 breaks `` `inline `` / `` code`, a [link]… ``; `long.md` line 5 breaks after `word11`, `word20`, `word29`, never inside a word (4.5) |
| F5 | Fixed | Front matter and HTML wrap by words in Rendered (2.6, 5.8) |
| F6, Q6 | Docs fixed | The guide now says one watch covers the folder on macOS and the 4,096 cap applies elsewhere; plan 3.7c is Linux only and the agent's macOS count is 82. Both match `deep_walk` (`crates/stede-services/src/lib.rs`): the `cfg!(target_os = "macos")` branch adds one recursive watch with no cap; elsewhere `walk_dirs` is capped by `deep_limit`; a polled (`/mnt`) root skips the deep walk, so only opened folders are watched, as the guide says. 3.7c itself wasn't run (no Linux) |
| F7, Q7 | Fixed; accepted behavior holds | Q7's steps: `f1.md` … `f9.md`, `f10.md`, `f11.md`, `f12.md` (3.1) |
| F8 | Fixed | `> [!NOTE]` and `> [!WARNING]` in `md.quote` (4.1) |
| F9 | Fixed | The too-large message wraps (4.8) |
| F10, F11, Q8 | Fixed; accepted behavior holds | Q8's steps: `Note` `#7aa2f7`, `Warning` `#e0af68`, plain quote `#bb9af7`; five distinct kinds in each theme; the guide's slot table lists `md.alert.*` (5.5) |
| F12 | Fixed for Raw; smaller for Rendered | With Raw leading the top text holds at every size; with Rendered leading it moves up to about 15 words (it was about 100), see F18 (6.7) |
| F13 | Fixed | `pattern not found: (x (not a valid regex)` (7.7) |
| F14 | Fixed | The heading leads with `.stede/local.toml` or `stede/config.toml`; the rest of the path is cut (9.6, 9.10) |
| F15, Q11 | Fixed; accepted behavior holds | Q11's steps: code 2, front matter and line numbers 8, quotes 5 (9.11) |
| Q3 | Accepted behavior holds | Q3's steps: `The GFM tour` and `Lists` bold, not underlined, with `━` and `─` under them (5.1) |
| Q4 | Accepted behavior holds | Q4's steps: the tree has the accent border, and `j` moves its selection to `long.md` (1.1) |
| Q9 | Accepted behavior holds | Q9's steps: plain rows at 34, 56 and 28 columns, `42` never split; see Q12 for CJK (5.6) |
| Q10 | Accepted behavior holds | Q10's steps: at `[2/4]` the lit `Code` heading is on row 2 of both panes (7.2) |
