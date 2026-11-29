# Phase 1: the reader

Goal (from `docs/architecture.md`): open a folder or a file and read it, with a file tree, a raw pane and a rendered pane that scroll together, search, themes and config layers. Writing comes in phase 2.

**Gate:** the GFM spec files render correctly. For all 672 examples in the vendored spec (`crates/stede-markdown/tests/gfm_spec.rs`), that means:
- no panics
- valid source ranges
- no text lost between comrak and the render model
- comrak's HTML, with our options, matching the spec's, apart from the exceptions listed in `HTML_EXCEPTIONS` (each with its reason), which don't change what the pane shows

The terminal drawing is checked by snapshot tests, and every example is laid out and drawn at widths 1, 10, 40 and 100 without panicking. Agreed with the owner on 2026-11-24.

**Exit deliverables:** a manual UX test plan for the reader, and a first draft of end-user docs for what this phase ships.

Each step is one PR through the `stede-pr-review` loop. Tick a step when its PR merges.

## Steps

- [x] **1. Core foundations** (`stede-core`, no new crates)
  - Keys in Vim notation, the action registry, keymaps as data (counts, sequences, timeout)
  - The layout model: open, folded or off panes, focus moves, `focus_one`, geometry
  - The modal stack, the key cheat sheet built from the live keymap, and the core loop with its view model
- [x] **2. Terminal shell** (`stede-tui`: ratatui, crossterm)
  - The event loop, drawing panes, strips, modals and the status line
  - Terminal restore on exit and on panic
  - `insta` snapshots on `TestBackend`
- [x] **3. Markdown render model** (`stede-markdown`: comrak)
  - A render model of blocks with style tokens and source line ranges, so scroll sync can map lines both ways
  - The GFM spec examples as a test suite: the phase gate (`crates/stede-markdown/tests/gfm_spec.rs`)
- [x] **4. Config and themes** (serde, toml)
  - Layers: defaults, user file, `.stede/config.toml`, `.stede/local.toml` (session `:set` needs the command line, phase 2; profiles are phase 3)
  - Errors carry file, line and key
  - Keymap overrides (including `[keys.probe]`, which the probe must load too; it uses the defaults until then), theme slots, and the dark default theme
- [x] **5. File tree and watcher** (`stede-services`: ignore, notify, tokio)
  - Open a folder or a file; respect `.gitignore`
  - The tree pane's keys
  - Watch for changes, polling on `/mnt/*` in WSL
  - Reload config live when a config file is saved (step 4 reads it once at start)
- [x] **6a. Opening files and the raw pane**
  - Files read and parsed off the input loop; reloaded when they change on disk
  - The raw pane, read-only for now, with line numbers and highlighting by block
  - Scrolling keys
- [x] **6b. The rendered pane and scroll sync**
  - The rendered pane drawing the render model: headings, lists, tasks, tables, code, quotes, alerts, links
  - Scroll sync both ways; Enter on a block jumps the raw pane to it
- [x] **7. Search**
  - `/` and `?`, `n` and `N`, smart case, all matches lit, in either pane
  - Patterns are regexes; one that doesn't parse is searched as plain text. Matches light as you type; `Esc` restores the search before; an empty pattern repeats the last. `<leader>h` clears the lights
  - The rendered pane lights matches in the text as drawn, so markup in a pattern (`**`) only lights in the raw pane
- [x] **8. Exit deliverables**
  - A UX test plan for the reader: `docs/ux-test/README.md`, with fixtures in `docs/ux-test/fixtures/`. The part a person does is `docs/ux-test/usability.md`
  - A first draft of end-user docs: `docs/user-guide.md`

### Follow-ups from the owner's answers

These came out of `docs/phase-1-questions.md` on 2026-11-24. Each is one PR through the review loop.

- [x] **9. comrak 1.2.0** (Q2): the major bump, taken early with the owner's waiver
- [x] **10. Showing hidden files** (Q8): a key and a `[tree]` setting to show dotfiles and ignored files, still hidden by default
- [x] **11. Recursive watching** (Q9): watch the whole tree, skipping ignored paths, so changes in folders not yet opened are seen

### Follow-ups from the UX test

The first run of the test plan is in [`ux-test/results-phase-1.md`](ux-test/results-phase-1.md). On 2026-11-29 the owner accepted the recommendations for its open questions, except for the probe's image (Q1) and the unfocused titles (Q5): those already behave as wanted, so neither changes. F2 (iTerm2's replies to the probe read as keys) waits for image support.

Each step is one PR through the review loop.

- [x] **12. Word wrapping, and keeping the place** (Q2, F5, F12)
  - The raw pane wraps by words: it breaks after a space or tab, or beside a wide character (CJK, emoji). A word wider than the pane splits by cells. The space between two words may hang past the edge, so it doesn't start the next row
  - Drawing, scrolling and search use the same rows
  - Front matter and raw HTML wrap by words in the rendered pane. Code blocks there still wrap at the cell
  - A resize, a fold or the line-number toggle keeps the place: the raw pane keeps the same text in its top row, the rendered pane the same share of its top block. The pane last scrolled leads and the other follows. After `Enter` in the rendered pane, neither does until a scroll, a search or an edit to the file: each keeps its own place. Going back restores both exactly
- [x] **13. The rendered pane and colors** (Q3, Q8, Q9, Q11, F8)
  - Level 1 and 2 headings keep their rule and lose the underline. Reword case 5.1 to match
  - Each alert kind has its own theme slot (`md.alert.note`, `.tip`, `.important`, `.warning`, `.caution`), with a distinct default in each theme. Fix the user guide's slot table, which gives the alerts' bar to `md.quote` (F11)
  - A table falls back to plain rows before it splits a word in a cell. Words longer than 12 cells may still split, so one long URL doesn't force the fallback
  - The built-in themes name their own 16-color values. Colors the user sets still take the nearest of the 16
  - The raw pane colors an alert's marker line as a quote
- [x] **14. Starting focus, tree order, search and messages** (Q4, Q6, Q7, Q10, F1, F9, F13, F14)
  - Opening a folder with no file focuses the tree
  - The tree sorts numbers by value (`f2` before `f10`)
  - When a search moves the view, the current match is on screen in both reader panes, even if the rendered pane then isn't on its last page
  - A pattern that isn't a valid regex says so even when nothing matches
  - `--help` describes `--version`; "can't open" messages wrap; the config problems window shows a file's name even when its path is cut
  - The docs say the 4,096-folder cap doesn't apply on macOS. In the test plan, case 3.7c becomes Linux only and moves out of the agent's cases on macOS
- [x] **15. Retest.** The `ux-tester` agent reruns the cases that steps 12 to 14 touch, and records the results

## Phase 0 checks that need real terminals

The phase 0 spike also asked for proof in real terminals, which CI can't give. Run `stede --probe` (`cargo run -p stede-tui -- --probe`) in each terminal. It prints a sample for each check and then echoes keys as STEDE.md sees them; `qq` (the `probe.quit` action) leaves. Tick what works:

| Check | iTerm2 | Ghostty | Terminal.app | kitty | WezTerm | GNOME Terminal | Windows Terminal (WSL) | tmux |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Keys: `<C-w>`, `<C-h>`/`<C-l>`, `<F1>`, `<Esc>` arrive intact | ✓ | ✓ | | ✓ | | | | |
| kitty text sizing (OSC 66) for headings | ✗ | ✗ | | ✓ | | | | |
| Sixel or kitty graphics for images | ✓ | ✓ | | ✓ | | | | |
| Truecolor | ✓ | ✓ | | ✓ | | | | |

A tick means it works, ✗ means checked and not supported, and a blank means not checked yet.
