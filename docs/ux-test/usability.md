# Usability test: the reader

This is the part of testing a person does. It looks for **pain points and confusion**, not pass or fail. It's unmoderated: you work alone, from the written tasks, and record as you go. A round takes 45–60 minutes.

Run it in your main terminal first. It also works for someone who has never seen STEDE.md, and their results will tell you more than yours about what's discoverable. If you've read the test plan or the user guide, say so on the record sheet.

Don't read the [facilitator notes](#facilitator-notes) at the end until you've finished.

## Setup

From the repo root. This makes a practice folder from the project's own docs, with its own config, so your files and settings aren't touched.

```sh
cargo build --locked --release -p stede-tui
export STEDE="$PWD/target/release/stede"
export U="$(mktemp -d "$HOME/stede-usability.XXXXXX")"
mkdir -p "$U/notes" "$U/config/stede"
cp -R CONTRIBUTING.md docs "$U/notes/"
mkdir -p "$U/notes/.claude" && cp -R .claude/skills "$U/notes/.claude/"
# Leave out what would give the tasks away
rm -rf "$U/notes/docs/ux-test" "$U/notes/docs/user-guide.md"
git -C "$U/notes" init -q
alias stede='XDG_CONFIG_HOME="$U/config" "$STEDE"'
echo "Practice folder: $U"
echo "Its XDG_CONFIG_HOME: $U/config"
```

## How to work

- Do the tasks in order. Each describes a goal, not the keys.
- Jot down what you're thinking, especially "I expected…" and "I wasn't sure whether…". Hesitation counts, even if you get there.
- When stuck, go down this ladder one step at a time, and record the lowest step you needed:
  - **H0:** only what you already know
  - **H1:** what's on the screen
  - **H2:** help inside the app
  - **H3:** `stede --help`
  - **H4:** `docs/user-guide.md` in the repo
- Stop a task after 5 minutes, mark it **gave up**, and move on. That's a useful result.
- Note every time you reach for something that isn't there: a key, the mouse, a command.

For each task, record:

| Field | Values |
| --- | --- |
| Outcome | Done, done with difficulty, wrong, or gave up |
| Time | Rough minutes |
| Help | H0–H4 |
| Ease | 1 (very hard) to 7 (very easy) |
| Notes | What confused you, what you expected, what you reached for |

## Tasks

**T1. First look.** Run `stede "$U/notes"`. Before pressing anything, look for 30 seconds. Write down what each part of the screen is, where you are, and what you think you can do next.

**T2. Find a document.** Open the architecture document and get to the part about running on different operating systems.

**T3. Find a fact.** Which linter does the project suggest by default, and why that one? Write down your answer.

**T4. Source and result.** Find the table of recommended libraries. What's the fallback for the text buffer? Then find the Markdown source for that same table.

**T5. Make room.** You want to read comfortably with nothing else competing for space. Set the screen up that way, read a few screens, then get your earlier layout back.

**T6. Follow a topic.** Find the places that discuss "scroll sync". Visit at least three, say how many there are, then make the screen calm again.

**T7. A tucked-away file.** This project has written instructions for reviewing pull requests, inside its `.claude` folder. Find them. How many review rounds do they require?

**T8. Someone else edits.** This is the AI workflow: an assistant rewrites a document while you read it. Open the architecture document and scroll to the middle of it. Pick a sentence and remember it. In another terminal tab, go to the notes folder (`cd` to the practice folder printed in setup, then `cd notes`) and run:

```sh
sleep 15; { printf '## Update from the assistant\n\nThe plan changed. See the new risk at the end.\n\n'; cat docs/architecture.md; printf '\n## New risk\n\nThe schedule slipped by one week.\n'; } > .update && mv .update docs/architecture.md
```

Go back to STEDE.md and wait. Did you notice the change? What happened to your place? Find out what's new.

**T9. Review a plan.** Open the phase 1 plan. As if you were reviewing an assistant's plan before approving it, work out what's finished, what's unchecked, and one question you'd ask. Pay attention to how reading feels, more than to the answer.

**T10. Copy a command.** In the contributing guide, find the setup commands. Get one of them onto your clipboard and paste it into a shell prompt (don't run it).

**T11. Make it yours.** Switch to a light appearance. Then make a key of your choice quit the app, and check that it works. This practice copy doesn't read your own settings: wherever any help says `$XDG_CONFIG_HOME`, use the folder that setup printed under that name, and leave `~/.config` alone.

**T12. Work in half a window.** Shrink the window to half your screen, as if it sat beside an AI chat. Open a document and read. Then make it as narrow as you'd ever realistically use it.

**T13. Learn a key without leaving.** Without using the user guide, find out how to move half a page at a time, and how to jump to a particular line.

**T14. Leave.** Quit. Is your terminal as you left it?

## After the tasks

### System Usability Scale

Rate each from 1 (strongly disagree) to 5 (strongly agree). Answer quickly.

| # | Statement | 1–5 |
| --- | --- | --- |
| 1 | I think that I would like to use STEDE.md frequently. | |
| 2 | I found STEDE.md unnecessarily complex. | |
| 3 | I thought STEDE.md was easy to use. | |
| 4 | I think that I would need the support of a technical person to be able to use STEDE.md. | |
| 5 | I found the various functions in STEDE.md were well integrated. | |
| 6 | I thought there was too much inconsistency in STEDE.md. | |
| 7 | I would imagine that most people would learn to use STEDE.md very quickly. | |
| 8 | I found STEDE.md very cumbersome to use. | |
| 9 | I felt very confident using STEDE.md. | |
| 10 | I needed to learn a lot of things before I could get going with STEDE.md. | |

Score: for odd items take the answer minus 1, for even items 5 minus the answer. Add them and multiply by 2.5, for 0–100. About 68 is the usual average across software. With one or two people, treat it as a baseline to compare later rounds against, not as a measure.

### Feel

These came from section 10 of the test plan. There are no right answers.

1. Is the default split between raw, rendered and tree comfortable at your usual terminal size?
2. Do the dark and light themes read well, in your terminal's own colors and in true color?
3. Does anything feel slow: opening a big folder, scrolling a long file, typing a search?
4. Is anything surprising, or missing from the cheat sheet?
5. Where did you reach for a key that wasn't there?

### Overall

1. What were the three most frustrating or confusing moments?
2. What worked well enough that it shouldn't change?
3. What would stop you using this daily for reading?

## Look and feel in real terminals

The test agent works inside tmux and can't judge any of this. Use the repo's fixtures. This block works in any new terminal window; run it from the repo root. It starts with an empty config, so nothing from T11 or your own settings carries over:

```sh
export STEDE="$PWD/target/release/stede"
export XDG_CONFIG_HOME="$(mktemp -d)"
mkdir -p "$XDG_CONFIG_HOME/stede"
"$STEDE" docs/ux-test/fixtures
```

Judge L1, L2 and L4 in the default dark theme first, then in the light one. A theme doesn't set the background, so for the light one, switch your terminal to a light profile too. Then run this and start STEDE.md again:

```sh
printf '[theme]\nname = "light"\n' > "$XDG_CONFIG_HOME/stede/config.toml"
```

| # | Look at | Question | From case |
| --- | --- | --- | --- |
| L1 | `tour.md`, rendered | Do headings, emphasis, strong, strikethrough, code and links each stand out as they should? | 5.1 |
| L2 | `tour.md`, further down | Do quotes, alerts, the table, front matter, HTML and the footnote read well? Are the quiet ones still legible? | 5.5, 5.8, 5.9 |
| L3 | `wide.md`, both panes, then search `東京` | Are table borders straight, with no clipped or overlapping CJK or emoji? | 4.6, 5.7, 7.11 |
| L4 | Unfocused panes, line numbers, status line | Can you read the dim text, and tell at once which pane has focus? | 2.1 |
| L5 | `long.md` | Is scrolling through the long paragraph smooth from either pane? | 6.3 |
| L6 | Typing a search quickly, scrolling by holding `j` | Any lag, flicker or tearing? | 7.14, 3.8 |
| L7 | Resizing the window by dragging | Does redrawing look clean? | 2.6 |
| L8 | A large repository of your own, with a build or `git checkout` running in it | Does it start and respond as fast as a small folder? | 3.7b |

### Compatibility pass

About 10 minutes in each other terminal you care about. A screenshot of anything odd is enough. It samples the test plan's ★ cases rather than rerunning each one.

In the new window, run the two `export` lines and the `mkdir` from the block above, from the repo root. Then:

1. Run `"$STEDE" --probe`, and press the keys it asks for.
2. Do L1 to L5 and L7.
3. In `long.md`, press `PageDown`, `PageUp`, `<C-f>` and `<C-b>`: do both panes move together? In `tour.md`, type `/code`, press `Enter` then `n`: are the matches lit in both panes? Press `<leader>?`: is the cheat sheet whole?
4. Press `<C-h>`, `<C-l>`, `<C-d>`, `<C-u>`, `F1` and `Esc`. Does each work, with no delay after `Esc`? (case 8.7)
5. Quit. Is the terminal clean? (case 1.6)

| Terminal | Probe | Looks | Keys | Clean exit | Notes |
| --- | --- | --- | --- | --- | --- |
| iTerm2 | Done 2026-11-28 | | | Passed 2026-11-28 | |
| Ghostty | Done 2026-11-28 | | | | |
| kitty | Done 2026-11-28 | | | | |
| Terminal.app | | | | | |
| tmux inside one of these | | | | | |
| WezTerm | | | | | |
| GNOME Terminal | | | | | |
| Windows Terminal (WSL) | | | | | |

## Recording a round

Copy this into `results-usability-<date>.md` beside this file.

```markdown
# Usability round, <date>

- Participant: <role, not name> · Vim experience: <none / some / daily>
- Had read the test plan or user guide: <yes / no>
- Terminal and size: <…> · Build: <git rev-parse --short HEAD>

| Task | Outcome | Time | Help | Ease 1–7 | Notes |
| --- | --- | --- | --- | --- | --- |
| T1 | | | | | |

SUS answers: <10 numbers> · Score: <0–100>

## Feel and overall
## Reached for, but missing

## Pain points

| # | Task | What happened | Severity 0–4 | Idea |
| --- | --- | --- | --- | --- |
```

Severity: **0** not a problem · **1** cosmetic · **2** minor, slows you down · **3** major, fix before delivery or early in the next phase · **4** blocker, you couldn't do the task.

Afterwards, remove the practice folder with `rm -rf "$U"`.

---

## Facilitator notes

Read after finishing. Mark each task against these.

Some documents in the practice folder mention keys, `docs/phase-1.md` and `docs/architecture.md` among them. If the participant learned a key that way, note it with the task: it says nothing about whether the app made the key discoverable.

| Task | Success looks like | Watch for |
| --- | --- | --- |
| T1 | Names the raw, rendered and tree panes, and knows which has focus | Not knowing how to reach the tree, or how to get help or quit |
| T2 | `docs/architecture.md` open at "Cross-platform notes" | Trouble moving focus or opening folders; wanting a fuzzy file finder |
| T3 | rumdl: a single Rust binary that knows GFM, MkDocs, MDX, Quarto and MyST | Wanting an outline or heading jumps; which pane they searched |
| T4 | "`String` per line", and the table's source in the raw pane | Whether the jump from rendered to source gets found |
| T5 | Only one reader pane open, then the layout restored | Folding one pane at a time versus focusing one; losing a pane |
| T6 | Visits matches, gives the count from the status line, clears the highlights | Confusion over the count, the current match or how to clear |
| T7 | Shows hidden files and finds the review skill: two rounds | Whether showing hidden files is discoverable |
| T8 | Notices the new first section and the new risk at the end | No sign that the file changed; the reading place moving |
| T9 | Any reasonable answer | Wrapping, line length, spacing, contrast, task boxes |
| T10 | One command pasted, with nothing extra | Mouse selection picking up borders, line numbers or the other pane. There's no copy command yet |
| T11 | Light theme on, and a custom key quits | Not knowing where config lives; this likely needs H4. STEDE.md doesn't change the terminal's background, so a light theme on a dark terminal looks wrong: record whether that confused them |
| T12 | Finds a usable narrow layout | The width where reading breaks down |
| T13 | Finds `<C-d>`, `<C-u>` and a count before `G` | Whether counts are discoverable at all |
| T14 | Quits cleanly | Not knowing how to quit without help |
