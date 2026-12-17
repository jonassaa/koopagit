# Settings dialog: modern layout with search — task plan

**Goal:** rebuild the Settings dialog as a sidebar of eleven categories with sections as cards, an
explanation under every setting, one context menu table with a preview, and a search across all
settings, without changing what is saved.

**Spec:** `docs/superpowers/specs/2026-12-17-settings-dialog-modern-layout-with-searc-design.md`
(issue #204). The plan cites its points as "point N".

## Drift

- Highlighting matched words (point 27). Slint 1.18's `StyledText` draws bold, underline and
  colour, but no background behind part of a text. Matched words in a result's label and
  explanation are drawn underlined in the theme's accent colour instead of on `Theme.pending`.
- Search keys (point 31). Slint has no loops, so Down and Up call `result-moved(int)`, and Rust
  picks the next result that can be chosen. With one match the line reads "1 setting matches
  “<text>”." instead of "1 settings match".
- Row highlight (point 30, Design "OptRow gains highlight"). The highlight is a root property
  `highlight-row` that a Slint `Timer` clears after 1.5 s, not a field in every `OptRow`. Same
  effect, and the Rust side does not need to rewrite the model to clear it.
- Scrolling (Design "Scrolling to a row or a section sets the scroll view's viewport-y"). The card
  or row computes its offset from `absolute-position`. A jump to another category is set by Rust
  after a short timer, so the new cards exist before they are asked to scroll.
- Side list width (point 38). Today the Hook list is 200 px and the Remote list 160 px. The spec
  says 160 px for both; the build uses 160 px for both.
- The tree's `TreeRow` and `CheckRow` structs go away; `KvRow` stays and gains `help`.
- Preview sample (points 33–34, Tests "ticking Top level for Pull"). Pull, Fetch and Push need
  a folder in `TABLE`, so the spec's sample (one changed file, `INGIT | ONLYONE`) never shows
  them, though the chosen sketch draws them in the submenu. The build keeps the spec's sample, and
  the preview test uses "Show log" (top level) and "Diff" (only with Shift) instead of Pull.

## Global constraints

- `settings.ini` keys, git config keys, defaults, and when they are written do not change (point 47).
- Window 860 × 640 px by default, at least 640 × 480 px; OK, Cancel, Apply bottom right (point 1).
- Sidebar 210 px, `Theme.side-bg`, right border; search placeholder "Search settings" (point 2).
- Category title 18 px bold; description muted (point 4). Card: `Theme.surface`, 1 px
  `Theme.border`, `Theme.panel-radius` (point 5). Help text 12 px `Theme.muted` (point 18).
- Classic draws the same layout with the Classic token values (point 7).
- Explanations: one or two sentences, at most 200 characters (point 18, Decision 12).
- "Not available in KoopaGit" badge, 60 % opacity, not choosable (point 26).
- Result count line: "<n> settings match “<text>”." / "No settings match “<text>”." (point 29).
- Highlight lasts 1.5 seconds (point 30).
- Context menu preview 240 px wide, heading "Preview" (point 33).
- Ctrl+F (Cmd+F on macOS) goes to the search field; Alt+A is always Apply (points 41, 44).
- No change to `theme.slint`, the launcher, the shell extensions or the settings file format.

## Files

- `crates/koopagit-dialogs/src/settings/pages.rs`: categories, sections, options with help,
  Advanced values with help, removed pages, `/page:` resolution.
- `crates/koopagit-dialogs/src/settings/search.rs` (new): the search index and matching; pure.
- `crates/koopagit-dialogs/src/settings/mod.rs`: dialog state per category, row map, context menu
  rows and preview, search results, wiring to Slint.
- `crates/koopagit-ui/ui/settings.slint`: the sidebar, cards, row views, context menu table and
  preview, result list, keys.
- `crates/koopagit-ui/ui/dialogs.slint`: the exported structs.
- `crates/koopagit-shell/src/menu.rs`: `settings_entries()` returns the help text too.
- `crates/koopagit-dialogs/tests/keyboard_misc.rs`: Settings keyboard tests on categories.
- `crates/koopagit-dialogs/tests/settings_readers.rs`: follows the section ids.
- `docs/divergences.md`, `CHANGELOG.md`: the divergence rows and the changelog entry.

## Tasks

### Task 1: categories, sections and cards

The dialog shows a sidebar of eleven categories (with their sections under the selected one) and
one category at a time as cards; hidden options and removed pages are gone; the context menu is
one table with two columns.

- Spec: points 1–17, 32 (table, legend, description text with "file manager"), 35–40, 43–47,
  Design for `pages.rs`, `mod.rs`, `settings.slint`, `menu.rs`; Tests for `pages.rs` (except
  help), `mod.rs` (rows, Restore Default, masks), `keyboard_misc.rs` (category navigation, Alt+A).
- Files: `pages.rs`, `mod.rs`, `settings.slint`, `dialogs.slint`, `menu.rs`, both test files,
  `docs/divergences.md`, `CHANGELOG.md`.
- Produces: `pages::Category { id, label, description }`, `pages::categories()`; `Page` with
  `category: usize`, `description`, `aliases`, `Special::{None, ContextMenu, Remote, Advanced,
  Hooks}`; `Opt::help` and the `help()` builder (texts come in task 3); `AdvEntry::help`;
  `default_page(pages, requested, in_repo) -> usize` returning a section index; `State` methods
  `show_category(c)`, `sections(c) -> Vec<usize>`, `row_map() -> Vec<(usize, usize)>`, `rows()`,
  `menu_rows()`, `menu_toggle(i, shift, on)`, `menu_restore()`; Slint `OptRow` with `section` and
  `help`, `SectionRow { title, description, kind }`, `MenuRow { label, help, top, shift }`, and
  the properties `categories`, `category`, `sections`, `jump-section`, `current-section`.
  `settings_entries() -> Vec<(u64, String, &'static str)>`.
- The "nothing is lost" test lists the 147 `(key, label)` pairs the pages saved before this
  change.

### Task 2: the context menu preview

Beside the table, a preview of the right-click menu that follows the unsaved masks, with the Shift
check box.

- Spec: points 33–34, Decision 9; Tests for `mod.rs` (Pull at top level, Shift hides and shows).
- Files: `mod.rs`, `settings.slint`.
- Produces: `State::menu_preview(shift) -> (Vec<String>, Vec<String>)` (top level, submenu; a
  separator is an empty string); Slint `preview-top`, `preview-sub`, `preview-shift`,
  `menu-preview-shift(bool)`.

### Task 3: explanations

Every setting, Advanced value and listed section carries its explanation, shown under the label.

- Spec: points 11, 18–22, Decision 12; Tests for `pages.rs` (help present, at most 200
  characters).
- Files: `pages.rs`, `mod.rs` (help into rows), `settings.slint` (Advanced help).
- Produces: non-empty `help` on every settable option, Clear row and the buttons point 18 names,
  `AdvEntry::help` for the read values, section descriptions.

### Task 4: search

A search field that lists matching settings, including hidden options and removed pages, and opens
the chosen one.

- Spec: points 23–31, 41–42, 43 (clears the search), Decisions 3, 8, 11; Design for `search.rs`;
  Tests for `search.rs`, `mod.rs` (choosing a result), `keyboard_misc.rs` (Ctrl+F, Escape, Enter,
  Ctrl+Tab from the field), help for removed pages and unavailable options.
- Files: `search.rs`, `pages.rs` (`REMOVED_PAGES`, help for unavailable options and unread
  Advanced values), `mod.rs`, `settings.slint`, `dialogs.slint`, `keyboard_misc.rs`,
  `docs/divergences.md`, `CHANGELOG.md`.
- Produces: `search::{Entry, Target, Hit, index, search}`; `pages::{Removed, REMOVED_PAGES}`;
  Slint `ResultRow { label, help, location, key, available }` as styled text, `search-text`,
  `results`, `result-index`, `searching`, `jump-row`, `highlight-row`, callbacks
  `search-edited(string)`, `result-chosen(int)`.

## Spec coverage

Part 1 (window) task 1. Part 2 (categories, sections, `/page:`) task 1; point 11 descriptions task
3. Part 3 (hidden and removed) task 1; point 17 task 4. Part 4 (explanations) task 3; the context
menu entry tooltip task 1. Part 5 (search) task 4. Part 6 (context menu) task 1, preview task 2.
Part 7 (config levels) task 1. Part 8 (keyboard) task 1, search keys task 4. Part 9 every task.
Docs: task 1 (layout, stub pages, unused options, Advanced, small UI differences, page renames,
keyboard row) and task 4 (search wording). Look check with `KOOPAGIT_SNAPSHOT`: after task 4.

## To-dos

None.
