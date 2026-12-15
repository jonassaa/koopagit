# Make the landing page look polished: task plan

## Goal

The landing page (`koopagit welcome`) gets a side column, entries with branch and last-opened time,
keyboard selection and a first-launch invitation, drawn with its own shapes in the theme's colours.

## Spec

`docs/superpowers/specs/2026-12-15-make-the-landing-page-look-polished-design.md`. The plan cites
its points ("point 7") and Design section and does not restate them.

## Drift

- `CHANGELOG.md` has no `### Changed` heading under `[Unreleased]` yet. The task that writes the
  entry adds the heading, between `### Added` and `### Removed`.
- Otherwise the tree matches the spec's "What is there today". Log tabs (#177) have landed on
  `main` in the log, but the page is still its own window (spec, Decision 3 of #178), so nothing
  changes for that.

- The spec writes the buttons as `&Open repository...` and `&Settings`. The repo's dialogs put no `&`
  in Slint text, and `DialogKeys` handles the access keys, so the captions have no `&`. Alt+O and Alt+S work.

## Global constraints

- Product name `KoopaGit` in visible text; identifiers stay lowercase.
- Window 760 × 520 px by default, minimum 600 × 400 px. Side column 210 px wide, 22 px top padding,
  16 px side and bottom padding. Icon 72 px, name bold 20 px.
- Entry 46 px high, 5 px corners, 4 px inside the panel. Panel 8 px corners. Pill 18 px high, 9 px
  ends, 11 px text, label cut at 180 px. The `×` is 22 × 22 px with 5 px corners.
- Colours only from `Theme` and `Palette`. No new theme setting. Two new tokens: `side-bg`, `card-bg`.
- Stored time: `History\RecentRepositories\opened<N>` holds `<seconds> <path>`. Refresh window is
  60 seconds (`REFRESH_SECS`). Every change writes both lists whole.
- The "Last opened" words are exactly the table in point 7. Future times read `Just now`.
- Windows, macOS and Linux all work. The Finder note shows on macOS only. The file manager name is
  `Finder`, `Explorer` or `Files`.
- Every change ends with `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and
  `cargo test` passing.

## File list

- `crates/koopagit-core/src/recent.rs`: the stored time, `Entry`, `entries`, `record` with a time.
- `crates/koopagit-proc/src/main.rs`: `record_recent` passes the current time.
- `crates/koopagit-dialogs/src/welcome.rs`: `opened_words`, `head_label`, kept entries and
  branch labels, new `RecentRow` fields, the version, file manager, selection, `settings` and key callbacks.
- `crates/koopagit-ui/ui/welcome.slint`: the new page: side column, entry, pill, `×`, list keys, invitation.
- `crates/koopagit-ui/ui/theme.slint`: tokens `side-bg` and `card-bg`.
- `crates/koopagit-ui/ui/images/folder-plus.svg`: the folder-with-plus outline.
- `crates/koopagit-dialogs/tests/keyboard_welcome.rs`: key behaviour of the list and the buttons.
- `docs/divergences.md`, `CHANGELOG.md`: the "Landing page" row and the changelog entry.

## Tasks

### Task 1: the stored last-opened time

Deliverable: `recent` stores and reads a time beside each path, and the launcher records it.
Spec: points 16 to 19, Design for `recent.rs` and `koopagit-proc`, the `recent.rs` tests.
Files: `recent.rs`, `koopagit-proc/src/main.rs` (and its test call sites).
Produces: `recent::Entry { path, opened: Option<i64> }`, `recent::entries(&Settings) -> Vec<Entry>`,
`recent::record(&mut Settings, &Path, now: i64) -> bool`, constants `OPENED` and `REFRESH_SECS`.
`list`, `remove` and `prune` keep their signatures and drop the `opened` value with the path.

### Task 2: the words, the branch label and the page's data

Deliverable: the pure functions and state the page needs, tested, with the rows carrying the new data.
Spec: points 5 to 7, 10 (open and remove behaviour kept), Design for `welcome.rs`, the `welcome.rs` tests.
Files: `welcome.rs`, `welcome.slint` (only the `RecentRow` struct gains `branch`, `detached`, `opened`).
Produces: `opened_words(secs: i64) -> String`; `head_label(&Path) -> Option<(String, bool)>`;
`State` keeping entries and branch labels read once in `run`; `show` builds rows with all fields,
words relative to the moment the page opened; `remove` drops from the kept lists too.

### Task 3: the new page

Deliverable: the page looks and behaves as points 1 to 4, 8, 9, 11 to 15 say, including the first-launch invitation, keys, Settings and docs.
Spec: Layout, An entry (points 5, 6, 8, 9), Keys and clicks, The empty list, Shapes and colours, Docs, the look check.
Files: `welcome.slint`, `theme.slint`, `folder-plus.svg`, `welcome.rs` (wiring), `keyboard_welcome.rs`, `divergences.md`, `CHANGELOG.md`.
Produces: `WelcomeDialog` properties `version`, `file-manager`, `selected`, `rows`, callbacks `settings()`,
`open(int)`, `remove(int)`, `open-repository()`, `close-window()`. Rust sets the first entry selected
on open, moves the selection after a removal, and spawns `settings` through `spawn_launcher`.
Check by rendering with `KOOPAGIT_SNAPSHOT` in Classic, Light, Dark, full and empty, and at 600 × 400 px.

## Spec walk

Points 1 to 4, 8, 9, 13 to 15: task 3. Points 5 to 7: task 2 (data) and task 3 (drawing). Points 10
and 11: task 3. Point 12: task 3. Points 16 to 19: task 1. Docs: task 3. Decisions 1 to 5 and 10 and 11: task 3. Decisions 6 to 8: tasks 1 and 2.
Decision 9: task 2. Task 2 ships alone (the page still looks as today, rows carry extra unused data).
