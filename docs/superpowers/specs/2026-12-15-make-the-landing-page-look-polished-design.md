# Make the landing page look polished

Issue: #183
Preview: 2026-12-15-make-the-landing-page-look-polished-design.preview.html

## Goal

The landing page from #178 (`koopagit welcome`) looks finished and inviting rather than like a
bare list of controls. A side column carries the KoopaGit logo, name, version and buttons. The
recent repositories are easy to scan: each entry shows the folder name, the current branch, when
it was last opened and the full path. A first launch shows an invitation to open a repository.
Hover and selected entries are clearly marked, and the layout holds up when the window is
resized, on macOS, Windows and Linux.

The page stays in Slint and uses the theme's colours (`theme.slint`). No theme setting is added.
TortoiseGit has no landing page, so its look follows the owner's answers and the chosen sketches.

## What is there today

- `crates/koopagit-ui/ui/welcome.slint`: one column. A 48 px icon and the heading `KoopaGit`,
  the label `Recent repositories`, a `Panel` with a `ListView` of 46 px rows (bold name, muted
  path, a `Remove` button on each row), the macOS Finder note, and a row with
  `Open repository...` and `Close`. Hover uses `Theme.hover` in Light and Dark and
  `Theme.highlight` in Classic. Rows are square in Classic (`Theme.row-radius` is 0). The window
  is 560 × 440 px, at least 400 × 300 px. Enter does nothing. There is no keyboard selection.
- `crates/koopagit-dialogs/src/welcome.rs`: `row(path) -> (name, path)`, a `State` with the
  settings and the shown paths, and the callbacks `open`, `remove`, `open-repository` and
  `close-window`.
- `crates/koopagit-core/src/recent.rs`: the list in `settings.ini` as
  `History\RecentRepositories\path<N>`, at most 20, with `list`, `record`, `remove` and `prune`.
  It stores no time. `record` returns false and writes nothing when the path is already first.
- `crates/koopagit-proc/src/main.rs`: `record_recent` reloads the list's keys, calls
  `recent::record` and saves.
- `crates/koopagit-core/src/repo.rs`: `Repo::current_branch` (`None` when HEAD is detached) and
  `Repo::head_id`.
- `crates/koopagit-dialogs/src/format.rs`: `relative_time` and the Log's `relative_words`. Both
  say "3 days ago" style text, but neither says "Yesterday" or "Last week".
- Log tabs (#177) have not landed, so the page stays its own window (#178, Decision 3).

## Behaviour

### Layout

1. **The window** is 760 × 520 px by default, can be resized, and is at least 600 × 400 px. The
   title stays `KoopaGit`.
2. **The side column** is on the left, 210 px wide at every window size. From top to bottom,
   centred:
   - the KoopaGit icon (`images/koopagit.png`) at 72 px;
   - `KoopaGit` in bold, 20 px;
   - `Version <version>` in the muted colour, where `<version>` is the crate version
     (`env!("CARGO_PKG_VERSION")`, today `0.2.0`);
   - 14 px of space;
   - the buttons `&Open repository...` (the primary button) and `&Settings`, each as wide as the
     column less its padding;
   - empty space that grows;
   - `Close` at the foot, as wide as the other buttons.

   The column has 22 px padding at the top and 16 px at the sides and the bottom. A 1 px line in
   `Theme.border` separates it from the right side.
3. **The right side** fills the rest. From top to bottom, with 16 px padding and 10 px between
   parts:
   - the label `Recent repositories`, 12 px, semi-bold, in the muted colour;
   - the list panel, which takes all the height left and scrolls when the entries do not fit;
   - on macOS only, the Finder note from #178 with the same text, in 11 px text on
     `Theme.notice-bg`, with 6 px rounded corners and 7 × 10 px padding.
4. **Resizing.** The side column keeps its width. The list panel grows and shrinks with the
   window. In an entry, the time stays at the right end, and the path and the folder name are
   cut with "..." when they do not fit. A branch label longer than 180 px is cut with "...".

### An entry

5. **What an entry shows.** Each entry is 46 px high, with 10 px padding on the left. The first
   line holds the folder name in bold (the full path for a root, as #178's `row` does), then the
   branch label, then, at the right end, when it was last opened in the muted colour. The second
   line holds the full path in the muted colour, at 12 px.
6. **The branch label** is a pill, 18 px high with 9 px rounded ends, in 11 px medium-weight text.
   - On a branch, it shows the branch's short name (`Repo::current_branch`), in the colours of a
     local branch label in the Log (`Theme.chip-bg(1)`, `chip-fg(1)`, `chip-border(1)`). An
     unborn branch shows its name too.
   - With a detached HEAD, it shows the first 7 characters of the commit id (`Repo::head_id`) in
     the monospace font (`Cascadia Code`, as the diff pane uses), in the colours of the "other"
     label kind used for stashes (`Theme.chip-bg(4)`, `chip-fg(4)`, `chip-border(4)`).
   - When the folder exists but no repository opens there, or HEAD cannot be read, the entry shows
     no label.
   The page reads the branch of every entry once, when it opens, with
   `Repo::discover_including_bare` on the entry's path. After a removal it keeps the labels it
   read and does not read them again.
7. **Last opened.** The time an entry was last recorded, as words relative to the moment the page
   opened:

   | Time since it was recorded | Words |
   |---|---|
   | under 1 minute | `Just now` |
   | 1 minute to under 1 hour | `1 minute ago`, `<n> minutes ago` |
   | 1 hour to under 24 hours | `1 hour ago`, `<n> hours ago` |
   | 24 hours to under 48 hours | `Yesterday` |
   | 2 days to under 7 days | `<n> days ago` |
   | 7 days to under 14 days | `Last week` |
   | 14 days to under 30 days | `<n> weeks ago` (whole weeks) |
   | 30 days to under 60 days | `Last month` |
   | 60 days to under 365 days | `<n> months ago` (days / 30) |
   | 365 days to under 730 days | `Last year` |
   | 730 days or more | `<n> years ago` (days / 365) |

   A time in the future counts as `Just now`. An entry recorded before this change has no stored
   time and shows no words.
8. **The remove button** is a 22 × 22 px `×` with 5 px rounded corners at the right end of the
   entry. It shows only on the entry under the pointer, in the normal text colour on a
   `Theme.border` background. A click on it removes the entry, as
   `Remove` does today (#178, point 5). Its accessible name is `Remove from list`. The space it
   takes is kept on every entry, so the time does not move when the pointer comes in.
9. **Hover and selection.**
   - The entry under the pointer gets `Theme.hover` in Light and Dark and `Theme.highlight` in
     Classic, as today.
   - The selected entry gets `Theme.selection` in every theme. A selected entry under the pointer
     keeps the selection colour.
   - Entries have 5 px rounded corners and sit 4 px inside the panel in every theme, also in
     Classic.

### Keys and clicks

10. **Clicks** do what #178 settled. A single click on an entry, outside its `×`, opens its Log
    and closes the page. A missing folder is removed with the message
    `The folder <path> no longer exists.`
11. **Keys.** When the page opens, the list has the keyboard focus and the first entry is
    selected.
    - Up and Down move the selection by one entry. Home and End go to the first and the last
      entry. The list scrolls so that the selected entry is visible.
    - Enter opens the selected entry, as a click on it does.
    - Delete removes the selected entry, as its `×` does. The selection then moves to the entry
      that took its place, or to the new last entry.
    - Alt+O presses `Open repository...`, Alt+S presses `Settings`, and Escape closes the page.
    - With no entries, Enter, Delete and the arrows do nothing.
12. **Settings** opens the Settings dialog in its own launcher process
    (`spawn_launcher(&Invocation::new("settings"))`). The landing page stays open.

### The empty list

13. With no entries, the list panel keeps its place and shows, centred in it, a column at most
    360 px wide:
    - a folder picture with a plus sign, 56 × 46 px, drawn in `Theme.accent`
      (`images/folder-plus.svg`, a one-colour outline drawn with `colorize`);
    - the heading `No recent repositories yet`, bold, 15 px;
    - the sentence `Open a folder that holds a git repository. KoopaGit lists it here, and every
      repository you open in KoopaGit after it.` in the muted colour, centred and wrapped;
    - a primary `Open repository...` button. It does what the side column's button does;
    - the hint `You can also right-click a folder in <file manager> and choose a KoopaGit
      command.` in the muted colour, 12 px. `<file manager>` is `Finder` on macOS, `Explorer` on
      Windows and `Files` on Linux.
    The heading and the sentence replace #178's text `No recent repositories yet. Repositories
    you open in KoopaGit appear here.`

### Shapes and colours in each theme

14. The page draws its own shapes in Classic, Light and Dark alike: the list panel has 8 px
    rounded corners, entries have 5 px corners, branch labels are pills, and the `×` and the
    Finder note have rounded corners. Classic otherwise draws square lists, so this is a
    difference from the other dialogs in Classic, recorded in `docs/divergences.md`.
15. All colours come from `Theme` and the style's `Palette`. Two tokens are added to
    `theme.slint`:

    ```slint
    // The landing page's side column and list panel.
    out property <brush> side-bg: !modern ? Palette.alternate-background : dark ? #1a1c21 : #eceef2;
    out property <brush> card-bg: !modern ? Palette.background : surface;
    ```

    The side column uses `side-bg` and the list panel uses `card-bg` with a 1 px `Theme.border`
    line. In Classic, the colours follow the system's light or dark mode, as every dialog does.

### The stored time

16. **Where.** Beside the existing `path<N>` list, under the same key, a second list
    `History\RecentRepositories\opened<N>` holds `<seconds since 1970> <path>`: the number, one
    space, then the path. `opened0` is the most recent, in the same order as `path<N>`. A path
    whose time is unknown has no `opened` value.
17. **Reading.** The time of a path comes from the `opened` value whose text after the first space
    equals the path exactly. A value without a space, with a number that does not parse, or for a
    path that is not in `path<N>` is ignored. So a list that an older KoopaGit reordered still
    shows the right time for each path, or none.
18. **Recording.** `record` now takes the time. It puts the path first and stores the time for it.
    When the path is already first and its stored time is less than 60 seconds older than the new
    time, nothing changes and nothing is written, so a burst of commands does not write the file
    each time. Otherwise the change is saved as #178 settled.
19. **Remove and prune** take the path's `opened` value out with it. Every change writes both lists
    whole, so no stale `opened<N>` key is left.

## Design

- **`crates/koopagit-core/src/recent.rs`.**

  ```rust
  pub const OPENED: &str = "opened";
  /// One entry: the path and when it was last recorded (seconds since 1970).
  #[derive(Debug, Clone, PartialEq, Eq)]
  pub struct Entry { pub path: PathBuf, pub opened: Option<i64> }
  /// Most recent first, with their times (points 16 and 17).
  pub fn entries(settings: &Settings) -> Vec<Entry>;
  /// Puts `repo` first with the time `now` (point 18). False when nothing changed.
  pub fn record(settings: &mut Settings, repo: &Path, now: i64) -> bool;
  ```

  `list`, `remove` and `prune` keep their signatures. A private `write(settings, &[Entry])`
  writes both lists with `Settings::set_history`, and every change goes through it. The window of
  60 seconds is a constant, `REFRESH_SECS`.
- **`crates/koopagit-proc/src/main.rs`.** `record_recent` passes the current time (seconds since
  1970 from `SystemTime::now()`) to `recent::record`. Nothing else changes there.
- **`crates/koopagit-dialogs/src/welcome.rs`.**
  - `RecentRow` gains `branch: string`, `detached: bool` and `opened: string`.
  - A pure function `fn opened_words(secs: i64) -> String` gives the words of point 7 for a
    number of seconds.
  - A function `fn head_label(path: &Path) -> Option<(String, bool)>` gives the branch name and
    `false`, or the short commit id and `true` for a detached HEAD, or `None` (point 6).
  - `State` keeps the entries and their branch labels, read once in `run`. `show` builds the rows
    from them. `remove` drops the entry from the kept list too.
  - `run` sets `version` from `env!("CARGO_PKG_VERSION")` and `file-manager` from the OS
    (`Finder`, `Explorer`, `Files`, by `cfg!(target_os)`), and wires the new callback
    `settings()` to point 12.
- **`crates/koopagit-ui/ui/welcome.slint`.** Rebuilt as the layout above:
  `WelcomeDialog inherits KoopaWindow`, with `DialogKeys` around a `HorizontalLayout` of the side
  column and the right side. New properties `version`, `file-manager` and `selected` (the
  selected row, -1 with none), and the callback `settings()`. The list keeps `ListView`. A
  `FocusScope` around it handles the keys of point 11 and calls `open(int)` and `remove(int)`.
  The branch pill and the `×` are small components in the same file. `DialogKeys` keeps
  `ok-enabled: false`, so Enter reaches the list. Its `access-key` handles `o` and `s`.
- **`crates/koopagit-ui/ui/theme.slint`.** The tokens `side-bg` and `card-bg` (point 15).
- **`crates/koopagit-ui/ui/images/folder-plus.svg`** (new): a folder outline with a plus, one
  colour, 56 × 46 view box.
- No change to the launcher's commands, the shell extensions, the installers or the macOS host.

## Docs

- `docs/divergences.md`, the "Landing page" row: add that the page has a side column with the
  logo, version, "Open repository...", "Settings" and Close; that entries show the branch and
  when they were last opened (stored as `History\RecentRepositories\opened<N>`); that a first
  launch shows an invitation with a second "Open repository..." button; and that the page draws
  rounded panels, entries and labels in every theme, also in Classic. Reason: at the user's
  request (#183).
- `CHANGELOG.md`, under `[Unreleased]`, `### Changed`: one entry saying that the landing page has
  a new look with a side column and a **Settings** button, that entries show the branch and when
  they were last opened, that the arrow keys, Enter and Delete work in the list, and that a first
  launch shows how to open a repository.

## Tests

- `crates/koopagit-core/src/recent.rs`:
  - `record` with a time stores `opened0` as `<time> <path>` and `entries` returns it.
  - `record` of the first path with a time less than 60 seconds newer returns false and changes
    nothing. With a time 60 seconds or more newer, it returns true and stores the new time.
  - `record` of a path further down moves its time with it, and other entries keep theirs.
  - `entries` ignores an `opened` value without a space, with a bad number, or for a path not in
    the list, and gives `None` for a path without one.
  - `entries` after an older KoopaGit reorders only the `path<N>` keys (set the keys directly)
    still gives each path its own time.
  - `remove` and `prune` drop the path's `opened` value and leave no stale `opened<N>` key.
  - The existing tests pass with `record` taking a time.
- `crates/koopagit-dialogs/src/welcome.rs`:
  - `opened_words` at each boundary of point 7: 0, 59, 60, 119, 120, 3 599, 3 600, 7 200,
    86 399, 86 400, 172 799, 172 800, 604 799, 604 800, 1 209 599, 1 209 600, 2 591 999,
    2 592 000, 5 183 999, 5 184 000, 31 535 999, 31 536 000, 63 071 999, 63 072 000, and a
    negative number.
  - `head_label` for a new repository on `main` with a commit gives `("main", false)`, after
    `git checkout --detach` gives the first 7 characters of the commit and `true`, and for a
    folder with no repository gives `None`. The repository is made in a temporary folder with the
    `git` CLI in a `tempfile` folder.
- `crates/koopagit-proc/src/main.rs`: the existing tests still pass.

The look is checked by rendering the page with `KOOPAGIT_SNAPSHOT=<png>` in Classic, Light and
Dark (`KOOPAGIT_THEME`), with a full list and with an empty one, and at 600 × 400 px.

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass on the
workspace.

## Chosen sketches

- **How is the landing page laid out?** Chosen: a side column with the buttons
  (`.breeze/input/sketches/df0f4b56-c0ad-4e2e-8ea2-c7e80779f129.html`). The build takes the
  arrangement: the left column with the larger logo, the name, the version, the buttons and Close
  at its foot, and the list with the Finder note on the right. It departs from the sketch in one
  place: the sketch has a "Clone..." button, and the page has none, because the answer to the
  buttons question was "also settings" (Decision 4).
- **What does each recent-repository entry show?** Chosen: name, branch, path and last opened
  (`.breeze/input/sketches/1459fbec-852c-4cd7-9c6f-89229163e6ce.html`). The build takes the
  entry: the bold name with the branch pill, the time at the right, the muted path below, the
  grey pill with a short commit id for a detached HEAD, and the `×` only on the entry under the
  pointer. The sketch draws the entries in the one-column layout. The page draws them in the side
  column layout (Decision 1).
- **What does the landing page show on a first launch?** Chosen: an invitation in the list
  (`.breeze/input/sketches/bdb4f7c0-c0cb-4112-aaf0-6812180c844c.html`). The build takes the
  folder picture, the heading, the sentence, the second "Open repository..." button and the hint
  about the file manager, centred in the list panel. The sketch's folder has a faint fill. The
  page draws an outline only, because a `colorize`d image has one colour.

## To-dos

None.

## Decisions

### Decision 1: How is the landing page laid out?

- **One column with a header.** The logo and "Open repository..." in a header above the list.
- **A side column with the buttons.** The logo, name, version and buttons on the left, the list on
  the right, in a wider window.
- **A centred welcome.** A large logo and the button centred above a narrower list.

**Recommended:** one column with a header.
**Chosen:** a side column with the buttons, as the chosen sketch shows.
**Why:** the owner chose it in the first round. It needs a wider window, so the default becomes
760 × 520 px and the minimum 600 × 400 px.

### Decision 2: What does each recent-repository entry show?

- **Name and path.** As today, with a letter tile.
- **Name, branch, path and last opened.** Needs a stored time.
- **One compact line.** All four on one line.

**Recommended:** name, branch, path and last opened.
**Chosen:** name, branch, path and last opened, as the chosen sketch shows.
**Why:** the issue lists all four, and the owner chose this option. Two lines keep the path
readable at the default width.

### Decision 3: How far does the page go beyond the look of the other dialogs?

- **The same as the other dialogs.** Square and flat in Classic, the default theme.
- **Its own shapes, the theme's colours.** Rounded panel, entries and labels in every theme, with
  the theme's colours.
- **A KoopaGit look of its own.** Fixed brand colours in every theme.

**Recommended:** its own shapes, the theme's colours.
**Chosen:** its own shapes, the theme's colours.
**Why:** the owner chose it. Most people see the default Classic theme, and the page is
KoopaGit's own, with nothing in TortoiseGit to match. Taking the colours from the theme keeps
light and dark mode working and adds no theme setting.

### Decision 4: Which buttons does the page have?

- **Open repository and Close.** As #178 settled.
- **Also Clone and Settings.** Two more dialogs reachable from the page.
- **Also Settings.** One more button, for the Settings dialog.

**Recommended:** Open repository and Close.
**Chosen:** also Settings.
**Why:** the owner answered "also settings". A first-time user can set their name, email and
theme from the page. Clone was not asked for, so it stays out.

### Decision 5: What does the page show on a first launch?

- **A quiet message.** Today's sentence in the list.
- **An invitation in the list.** A picture, a heading, a sentence, a second "Open repository..."
  button and a hint about the file manager's menu.
- **Getting-started steps.** Three numbered steps instead of the list.

**Recommended:** an invitation in the list.
**Chosen:** an invitation in the list, as the chosen sketch shows.
**Why:** the owner chose it. It tells a new user both ways into KoopaGit without replacing the
list's place on the page.

### Decision 6: Where is the time an entry was last opened stored?

- **A second list, `opened<N>`, whose values carry the path: `<seconds> <path>`.** Each time is
  found by its path, so a list reordered by an older KoopaGit never shows a wrong time.
- **A second list, `time<N>`, matched to `path<N>` by position.** Simpler, but an older KoopaGit
  that reorders `path<N>` gives every entry the wrong time.
- **The time inside the `path<N>` value.** An older KoopaGit would then read the time as part of
  the path and drop every entry as missing.

**Recommended:** a second list whose values carry the path.
**Chosen:** a second list whose values carry the path.
**Why:** it lives under the same key, so #178's reload and save of that key cover it. It keeps
`path<N>` readable by the KoopaGit that is installed today, and a mixed install cannot attach a
time to the wrong repository.

### Decision 7: When does recording update the time of the first entry?

- **When the stored time is at least 60 seconds old.** A burst of commands writes the file once.
- **Every time.** Every command writes `settings.ini`.
- **Never, when the path is already first.** The time would be wrong for someone who works in one
  repository all day.

**Recommended:** when the stored time is at least 60 seconds old.
**Chosen:** when the stored time is at least 60 seconds old.
**Why:** the words on the page are never finer than a minute, so a minute of delay is invisible,
and #178 avoided a write on every command for the same reason.

### Decision 8: How is the time shown?

- **New words for the page: `Just now`, `<n> minutes ago`, `Yesterday`, `Last week`, ...**
  As the chosen sketch shows.
- **The Log's `relative_words`.** Upstream's "3 Days ago" style, with capitals and no
  "Yesterday".
- **A date and time in the locale's format.** Exact, but harder to scan.

**Recommended:** new words for the page.
**Chosen:** new words for the page.
**Why:** the owner chose the option that names "5 minutes ago" and "Yesterday". The Log's words
follow TortoiseGit's Log and stay as they are there.

### Decision 9: When is each entry's branch read?

- **Once, when the page opens, in the page's process.** Up to 20 repositories opened with `gix`.
- **On a background thread, filling the labels when done.** The window shows sooner on a slow
  network share.

**Recommended:** once, when the page opens.
**Chosen:** once, when the page opens.
**Why:** opening a repository and reading HEAD takes milliseconds. The page already checks every
folder on disk before it shows (#178, point 13), so a slow share already delays it, and a thread
adds code for no visible gain.

### Decision 10: How does the keyboard work in the list?

- **The list has the focus, the first entry is selected; arrows, Home, End, Enter and Delete
  work.** Enter opens the most recent repository at once.
- **No selection, as today.** The page needs the mouse.

**Recommended:** the list has the focus, with arrows, Enter and Delete.
**Chosen:** the list has the focus, with arrows, Enter and Delete.
**Why:** the issue asks for a selected state, and a selection needs keys to move it. Enter on
the most recent repository is the fastest way back to work. Delete matches the `×`.

### Decision 11: Does the landing page close when Settings opens?

- **It stays open.** Settings does not open a repository.
- **It closes.** As it does after opening a repository.

**Recommended:** it stays open.
**Chosen:** it stays open.
**Why:** #178 closes the page because the Log replaces it (#178, Decision 6). After Settings, a
person still has to pick a repository.
