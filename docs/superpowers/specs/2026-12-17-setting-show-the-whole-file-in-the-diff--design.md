# Setting: show the whole file in the diff view by default instead of folding unchanged lines

Issue: #205

## Goal

A setting in the Settings dialog chooses how the built-in diff pane opens a file: with runs of
unchanged lines folded into "⌄ N unchanged lines" bars (today's behaviour, and the default), or
showing the whole file.

- The setting is the checkbox "Collapse unchanged lines" in Diff, merge and blame › Diff viewer.
  It is stored under TortoiseGitMerge's own key, `TortoiseGitMerge\Collapsed`.
- When it is off, every file opened in Compare Revisions, the Log's diff pane and the
  KoopaGitMerge two-way view starts unfolded. Nobody has to press ≡ or open each bar.
- The ≡ toolbar button still switches between the two views for the file on screen. The next file
  the pane opens starts from the setting again.
- The settings search finds the option by its label, its explanation (which says "whole file") and
  its key.

## What is there today

- `crates/koopagit-ui-common/ui/diffpane.slint`: the `DiffPane` global has
  `in-out property <bool> whole-file` (no default, so `false`: folded). The ≡ button flips it, with
  the tooltip "Collapse unchanged lines" when it is on and "Show the whole file" when it is off.
  A change from the UI calls `whole-file-changed()`.
- `crates/koopagit-dialogs/src/diffpane.rs`:
  - `apply_font(c, s)` gives a pane its font and tab size from settings. KoopaGitMerge's two-way
    window calls it (`viewers.rs`). Compare Revisions (`filediff.rs`) and the Log (`log.rs`) call
    it through `setup_builtin(c, s)`.
  - `DiffPaneModel::set` shows another file: it clears the opened fold bars, but it keeps
    `whole-file` as it is. So once a person presses ≡ in a window, every later file of that window
    is shown whole, and a file never starts whole otherwise.
  - `DiffPaneModel::replace` shows the same file diffed again (a whitespace or case option, or a
    KoopaGitMerge block edit). It keeps the reader's place, the opened bars and `whole-file`.
    `show_file` calls `replace` for the same file and `set` for another one.
- `crates/koopagit-core/src/diffload.rs`: `fold(rows, whole_file, expanded)` builds the view. It
  does not change.
- `crates/koopagit-dialogs/src/settings/pages.rs`: `diff_viewer()` builds the Diff viewer section:
  the two program choices, then the group "Font" with "Font:", "Font size:" and "Tab size:". The
  search (`settings/search.rs`) indexes every option of every section by label, help, section and
  key, so a new option is found without other code.
- Upstream TortoiseGitMerge keeps View › Collapse ("Collapse unchanged sections", Ctrl+L) in the
  registry value `Software\TortoiseGitMerge\Collapsed`, a DWORD, 0 by default (the installed
  `TortoiseGitMerge.exe` holds the key). The menu command flips it, so upstream remembers the last
  choice. No page of upstream's Settings dialog shows it.

## Behaviour

### 1. The option

- Settings › Diff, merge and blame › Diff viewer gets a new group "View" after the group "Font".
  It holds one checkbox:
  - Label: "Collapse unchanged lines".
  - Key: `TortoiseGitMerge\Collapsed`, stored as `1` (checked) or `0` (cleared), like every other
    checkbox of the dialog.
  - Default: checked (`1`), so a person who never touches it keeps today's folded view.
  - Explanation, under it: "The built-in diff view opens each file with long runs of unchanged
    lines folded into bars. Clear it to see the whole file each time a file opens. The ≡ button switches the file on
    screen."
- OK and Apply save it like the other options. The option shows the value as it is read from
  `settings.ini`, and a missing key shows as checked.

### 2. How a pane reads it

- A window reads the setting when it opens, like the font and the tab size. A window that is open
  when the setting changes keeps the value it read. The next window it opens, or the next start of
  the program, uses the new value.
- A missing value, or one that is not a number, counts as checked (folded). `0` means the whole
  file; any other number means folded. This is `Settings::bool(key, true)`.

### 3. A new file

- Each time the pane shows another file (`set`, and `show_file` for a file that is not the one on
  screen), `whole-file` is set from the setting before the rows are built. The file starts folded
  or whole as the setting says, with no opened bars.
- When the setting is checked, this is today's behaviour, with one change: a press of ≡ no longer
  carries over to the next file of the same window. The next file starts folded again.
- KoopaGitMerge's two-way window shows one file, so it opens folded or whole as the setting says.
  The first diff it computes before the window shows is already built in that view.

### 4. The same file again

- `replace` keeps `whole-file` as it is: a whitespace or case change, or a block edit in
  KoopaGitMerge, does not undo the reader's ≡ choice. This is today's behaviour.

### 5. The ≡ button

- It works as today: it flips `whole-file` for the file on screen and keeps the top row in view.
  It does not write the setting.

## Design

- `diffpane.slint`, `DiffPane` global: add `in property <bool> start-whole-file;` with the comment
  "How each new file starts: the whole file (`true`) or folded. Rust sets it from
  `TortoiseGitMerge\Collapsed`." It defaults to `false` (folded), so a pane that is given no
  settings (the tests, `examples/diffpane_perf.rs`) folds as today.
- `diffpane.rs`:
  - Add `pub const COLLAPSED: &str = r"TortoiseGitMerge\Collapsed";` beside `TAB_SIZE`, and
    `pub fn whole_file_setting(s: &Settings) -> bool`, which returns `!s.bool(COLLAPSED, true)`.
  - `apply_font` also sets `start-whole-file` and `whole-file` from `whole_file_setting(s)`. Its
    doc comment says it gives the pane its font, its tab size and how a file starts. Setting
    `whole-file` there too makes the first rows right in KoopaGitMerge, which calls `apply_font`
    before `DiffPaneModel::attach`.
  - `DiffPaneModel::set` copies `start-whole-file` into `whole-file` (through the `Access` trait,
    as `whole_file`/`set_whole_file` do today, with a new `start_whole_file()` read) before it
    calls `show`. Setting the property from Rust does not call `whole-file-changed()`, so no extra
    rebuild runs. `show` already stores the value it built with in `self.whole_file`. Its doc
    comment changes from "Shows `diff` folded" to "Shows `diff` folded or whole, as the setting
    says".
  - `replace`, `rebuild`, `set_whole_file` and `refresh_whole_file` do not change.
- `settings/pages.rs`, `diff_viewer()`: after the "Tab size:" option, add `group("View")` and
  `check("Collapse unchanged lines", r"TortoiseGitMerge\Collapsed", true)` with the explanation of
  section 1. A `// KoopaGit:` comment says the option is TortoiseGitMerge's View › Collapse, shown
  on this page with KoopaGit's default (`docs/divergences.md`).
- Nothing else reads the key. The conflict (three-way) view of KoopaGitMerge has no folding and
  does not change. Ctrl+L, upstream's shortcut, stays out of scope.

## Docs

- `docs/divergences.md`, row "Folding, overview ruler and current block":
  - The upstream column also says: "The View › Collapse choice is remembered in
    `TortoiseGitMerge\Collapsed` (0 by default); no settings page shows it."
  - The KoopaGit column replaces "folds by default" and "a new file starts folded again" with: the
    pane folds or shows the whole file as Settings › Diff, merge and blame › Diff viewer ›
    "Collapse unchanged lines" (`TortoiseGitMerge\Collapsed`, default 1, folded) says. Each newly
    opened file starts that way, with no bars opened. ≡ switches the file on screen and does not
    change the setting. A window reads the setting when it opens.
  - The reason column adds: the default stays folded, as before; the option is on a settings page
    because KoopaGit has no separate KoopaGitMerge menu bar to remember it from.
- Row "Diff font" names the Diff viewer section's options. Add "and "Collapse unchanged lines"
  (see Folding)" after the tab size sentence.

## Tests

- `diffpane.rs` unit tests: `whole_file_setting` gives `false` for a missing key, `"1"`, `"2"` and
  `"abc"`, and `true` for `"0"`.
- `crates/koopagit-dialogs/tests/diffpane.rs`, next to the test that ends with "A new file starts
  folded again":
  - With `start-whole-file` set to `true`, `set` shows every row (no fold bars) and
    `whole-file` is `true`. After `set_whole_file(false)` the rows fold. A `set` of another diff
    shows every row again.
  - With `start-whole-file` left `false`, `set_whole_file(true)` and then a `set` of another diff
    shows the new file folded.
  - `replace` after `set_whole_file(true)` keeps every row shown, with `start-whole-file` `false`.
  - `apply_font` with settings that hold `TortoiseGitMerge\Collapsed=0` sets both
    `start-whole-file` and `whole-file` to `true`; with no such key, both are `false`.
- `settings/pages.rs` tests:
  - `diff_viewer()` holds a `Kind::Check` option "Collapse unchanged lines" with
    `Store::Reg(r"TortoiseGitMerge\Collapsed", "1")`, after a group "View" that follows "Tab size:".
  - The test that compares the saved `(key, label)` pairs with `SAVED_BEFORE` keeps that list as it
    is (it records the pages before #204). It gets a second list, `ADDED_SINCE`, holding
    `(r"TortoiseGitMerge\Collapsed", "Collapse unchanged lines")`. Every pair of both lists must be
    saved, and the count must equal the two lists' lengths together.
  - `every_setting_is_explained` passes: the explanation is under 200 characters.
- `settings/search.rs` test: searching "whole file" and searching "Collapsed" both find the
  option, in the Diff viewer section.

## To-dos

None.

## Decisions

### Decision 1: Under which key is the setting stored?

- **`TortoiseGitMerge\Collapsed`.** Upstream's own key for View › Collapse, with its meaning
  (1 folds unchanged sections). Settings keys keep their upstream names in KoopaGit.
- **A new KoopaGit key, such as `TortoiseGitMerge\WholeFile`.** Reads the way the issue is
  worded, but no TortoiseGit setting has that name.

**Recommended:** `TortoiseGitMerge\Collapsed`.
**Chosen:** `TortoiseGitMerge\Collapsed`.
**Why:** the issue asks to reuse upstream's key when it has one, and the installed
`TortoiseGitMerge.exe` stores the Collapse state under exactly this name.

### Decision 2: What is the default?

- **Folded (`1`).** What KoopaGit does today. Nobody sees a change after an update.
- **The whole file (`0`).** Upstream's default.

**Recommended:** folded.
**Chosen:** folded.
**Why:** the issue keeps today's default unless upstream's should win, and the reason
`docs/divergences.md` gives for folding (long unchanged runs are noise when browsing many files in
the Log and Compare Revisions) still holds. Upstream's default is for one file at a time.

### Decision 3: What does ≡ do to the next file?

- **The next file starts from the setting.** ≡ changes only the file on screen.
- **≡ holds for the rest of the window.** Today's behaviour: the next files of that window keep
  the last ≡ choice, and only a new window starts from the setting.
- **≡ writes the setting.** As upstream's View › Collapse does: the choice holds for later files
  and later windows.

**Recommended:** the next file starts from the setting.
**Chosen:** the next file starts from the setting.
**Why:** the issue asks that every file opened starts unfolded when the setting says so, and that
≡ switches "the file on screen". A viewer button that changes a saved setting would surprise a
person who set it in the Settings dialog.

### Decision 4: How does the option look in the Settings dialog?

- **A checkbox "Collapse unchanged lines", checked by default.** Upstream's word, and the ≡
  tooltip's words. Checked is `1`, as the key means.
- **A checkbox "Show the whole file", cleared by default.** The issue's words, but it is stored
  as the opposite of what it shows, which no other checkbox of the dialog does.
- **A combo "Open files: Folded / Whole file".** Clear, but a combo for two values where every
  other on/off option is a checkbox.

**Recommended:** a checkbox "Collapse unchanged lines".
**Chosen:** a checkbox "Collapse unchanged lines".
**Why:** it stores the key's value as shown with the existing `check` helper, and its explanation
says "whole file", so the search finds it with the issue's words too.

### Decision 5: Where in the Settings dialog does it go?

- **Diff viewer, in a new group "View" after "Font".** Beside the other options of the built-in
  diff view.
- **Diff viewer, inside the group "Font".** No new group, but the option is not about the font.

**Recommended:** a new group "View".
**Chosen:** a new group "View".
**Why:** the #204 layout groups options by what they are for, and folding is not a font option.

### Decision 6: When does a window read the setting?

- **When the window opens.** As the font and the tab size are read today.
- **Again for each new file.** A change in the Settings dialog would reach an open Log, at the
  cost of reading `settings.ini` on every file change.

**Recommended:** when the window opens.
**Chosen:** when the window opens.
**Why:** it matches the other diff pane settings, and the Settings dialog is usually a separate
process, so nothing tells an open window that the file changed.
