# Settings dialog: modern layout with search, clearer grouping and explanations

Issue: #204
Preview: 2026-12-17-settings-dialog-modern-layout-with-searc-design.preview.html

## Goal

The Settings dialog is easy to find your way around and easy to understand. It is no longer a
copy of TortoiseGit's crowded property sheet:

- A search field finds a setting by its label, its explanation, its section or its settings key,
  across the whole dialog. A result says where the setting lives, and choosing it opens that
  place.
- Settings are grouped by what they are for, in eleven named categories. Related options sit
  together in sections with clear headings. The numbered pages ("Dialogs 1/2/3", "Colors 1/2/3",
  "Context Menu"/"Context Menu 2") are gone.
- Every setting has a short explanation under it. The context menu section says what the
  right-click menu is, and it shows a preview of the menu.
- The look fits the Classic, Light and Dark themes.

Every setting that works today still works. The `settings.ini` keys (upstream names), the
defaults, and the save, Apply and Cancel behaviour stay the same. The keyboard works as today,
with the changes this spec lists.

The user asked to differ from TortoiseGit here, so this is an allowed divergence. It is recorded
in `docs/divergences.md`.

## What is there today

- `crates/koopagit-ui/ui/settings.slint`: `SettingsDialog`. A 220 px page tree on the left
  (`tree: [TreeRow]`, with `depth`). On the right: the page title, the notice bar, the
  "Config source:" radios and the "Save to:" combo (`show-config-source`), a side list for the
  Remote and Hook Scripts pages (`show-remotes`), and a `ScrollView`. The scroll view holds the
  "Not available in KoopaGit yet." stub text, the context menu checklist (`show-checklist`, with
  "Select/deselect all" and "Restore Default"), the option rows (`rows: [OptRow]`, `kind` 0 to 11)
  and the Advanced list (`show-advanced`). OK, Cancel and Apply sit at the bottom. The window is
  860 × 640 px, at least 640 × 480 px.
- `crates/koopagit-dialogs/src/settings/pages.rs`: `pages(env)` builds 26 pages (fewer outside a
  repository) in upstream `CSettings::AddPropPages` order. Each `Page` has an `id` (upstream's
  `/page:` name), a `label`, a `depth`, a `special` (`None`, `Checklist(ext)`, `Remote`,
  `Advanced`, `Stub`, `Hooks`), a `config_source` and its `options`. Each `Opt` has a label, a
  `Kind`, a `Store` (where the value lives), and the flags `inherit`, `needs_repo`, `unavailable`
  and `restorable`. `ADVANCED` lists upstream's 52 hidden values, each with `read` set when
  KoopaGit reads it. `default_page` picks the page for `/page:`.
- `crates/koopagit-dialogs/src/settings/mod.rs`: `State` keeps the pages, the `current` page, the
  settings, one `GitPage` per page with a config source (keyed by page index), the remote and
  hook editors and the pending questions. `show_page` fills a page the first time it is shown.
  `rows()` builds the current page's rows. The edit callbacks take a row index into the page's
  options. `run` wires the window. Unavailable options are disabled, with
  " (not available in KoopaGit)" after the label.
- `crates/koopagit-shell/src/menu.rs`: `TABLE` holds every context menu entry with its bit,
  label and a one-line `help`. `settings_entries()` gives the checklist rows as `(bit, label)`.
  `build(sel, ms)` builds the menu for a selection and the masks.
- Callers open Settings on a page with `/page:`: `gitconfig` (Commit, Refs), `gitremote` (Pull,
  Push, Sync, Browse References), `dialog` (Log), `blame` (KoopaGitBlame), `smtp` (Send Mail).
- `crates/koopagit-dialogs/tests/keyboard_misc.rs` tests OK, Cancel, Apply, Ctrl+Tab and the page
  tree keys. `crates/koopagit-dialogs/tests/settings_readers.rs` checks that every saved key is
  read somewhere or marked unavailable.

## Behaviour

### 1. The window

1. The window keeps its size: 860 × 640 px by default, at least 640 × 480 px. OK, Cancel and
   Apply stay at the bottom right, with the same behaviour as today.
2. On the left is a sidebar, 210 px wide, in `Theme.side-bg`, with a border on its right. At its
   top is the search field, with the placeholder "Search settings". Under it are the eleven
   categories, one row each. The selected category is drawn with `Theme.selection` and in bold.
3. Under the selected category, the sidebar lists its sections, indented and in smaller, muted
   text. The section at the top of the visible part of the page is drawn in `Theme.accent`. A
   click on a section scrolls the page so that the section's card starts at the top.
4. The right side shows one category at a time. At its top: the category's name (18 px, bold)
   and a one-line description in muted text. Then the notice bar, as today. Then the category's
   sections, one card each, in a scroll view.
5. A card is drawn like the other panels: `Theme.surface`, a 1 px `Theme.border` border and
   `Theme.panel-radius` corners. The card's heading is the section's title, in semi-bold. A
   section may have a description under its heading, in muted text.
6. Inside a card, each setting is a row with its control and its label, and its explanation
   under the label (part 4). Check boxes and tri-state boxes sit left of their label. Text
   fields, numbers, combos and colour fields sit right of their label and explanation. A
   multi-line field and a row of radio buttons sit under their label and explanation, across the
   card's width. Buttons keep their size and sit at the left. A group
   heading inside a section (for example "User Info" in Git › Config values) is drawn in smaller,
   muted, semi-bold text. Rows are separated by a 1 px `Theme.border` line.
7. In Classic, the same layout is drawn with the Classic values of the theme tokens: square
   corners and transparent card backgrounds, as the other dialogs are drawn in Classic.

### 2. Categories and sections

8. The categories, their sections and where each section's options come from. A section keeps
   the options of its source in their order, with their labels, keys and defaults. "Group" means
   one group heading of a page today.

   | Category | Description under the title | Section (id) | Options from today's page |
   |---|---|---|---|
   | General | KoopaGit's language and look, and the programs it uses. | Language and theme (`main`) | General: group "KoopaGit" |
   | | | Git program (`gitexe`) | General: group "Git" / "Git for Windows" |
   | | | File status colours (`color1`) | Colors 1: group "Status and action colors", "Dark theme", "Restore Default" |
   | | | Alternative editor (`alternativeeditor`) | Alternative editor |
   | File manager | KoopaGit's entries in the right-click menu, and the status icons on files and folders. | Context menu (`look`) | Context Menu and Context Menu 2 (part 6) |
   | | | Icon overlays (`overlay`) | Icon Overlays |
   | Log | How the Log window and the revision graph show commits. | Commit list (`dialog`) | Dialogs 1: group "Log messages", without the two Gravatar options |
   | | | Avatars (`avatars`) | Dialogs 1: "Enable Gravatar", "Gravatar URL:" |
   | | | Describe (`describe`) | Dialogs 1: group "Describe" |
   | | | Graph colours (`color2`) | Colors 2, then Colors 3; one "Restore Default" at the end |
   | | | Revision graph colours (`revgraph`) | Colors 1: group "Revision graph", and a "Restore Default" |
   | Commit | The Commit dialog, and the rules a project sets for commit messages. | Commit dialog (`commitdlg`) | Dialogs 2: group "Commit", without its last note |
   | | | Project rules (`dialog3`) | Dialogs 3 |
   | Diff, merge and blame | The programs and viewers that show changes, resolve conflicts and show who changed each line. | Diff viewer (`diff`) | Diff Viewer |
   | | | Merge tool (`merge`) | Merge Tool |
   | | | Unified diff viewer (`udiff`) | KoopaGitUDiff |
   | | | Blame viewer (`blame`) | KoopaGitBlame |
   | Git | Your git identity and other git config values, and this repository's remotes. | Config values (`gitconfig`) | Git |
   | | | Remotes (`gitremote`), only in a repository | Remote |
   | Hooks and issue trackers | Scripts KoopaGit runs at certain steps, and links from commit messages to an issue tracker. | Hook scripts (`hooks`) | Hook Scripts |
   | | | Issue tracker (`bugtraqconfig`), only in a repository | Issue Tracker Config |
   | Network and email | How KoopaGit reaches remote servers, and how it sends patches by email. | Proxy and SSH (`proxy`) | Network |
   | | | Email (`smtp`) | Email |
   | Dialogs | Behaviour shared by the progress dialog and other dialogs. | Progress and other dialogs (`dialog2`) | Dialogs 2: group "Misc" |
   | Saved data | Data KoopaGit keeps between sessions, and how to clear it. | Saved data (`save`) | Saved Data, without group "Action log" |
   | | | Action log (`actionlog`) | Saved Data: group "Action log" |
   | Advanced | Hidden values for special cases. | Advanced (`advanced`) | Advanced (points 15 and 19) |

9. A group heading that became a section's title is not drawn again inside the card. The note
   "Further options for the commit dialog are on Dialogs 3 page." is dropped, since both sections
   now sit in one category.
10. Each "Restore Default" button resets the colours and the restorable options of its own
    section, by the rule it uses today for its page. So "Restore Default" in Graph colours resets
    the Colors 2 and Colors 3 values together. File status colours and Revision graph colours
    each reset their own values. "Dark theme" is not reset, as today.
11. These sections have a description under their heading:
    - Context menu: point 32.
    - Icon overlays: "The small status icons the file manager draws on files and folders in a
      repository."
    - Project rules, Config values and Issue tracker: the config levels sentence of point 37.
    - Hook scripts: "A hook runs a command of yours before or after an action, such as before a
      commit. Hooks are kept in KoopaGit's settings, not in the repository."
    - Advanced: "Only change these values if you know what you are doing." (today's warning).
    The build may add a description to another section when its title alone does not say what
    the section is for.
12. `/page:` keeps working with every upstream page id. The id names a section: the dialog opens
    on that section's category, scrolled to the section. Ids of pages that were merged or removed
    point to a section:

    | `/page:` | Opens |
    |---|---|
    | `extmenu` | File manager › Context menu |
    | `color3` | Log › Graph colours |
    | `overlays` | File manager › Icon overlays |
    | `gitcredential` | Git › Config values |
    | `bugtraq` | Hooks and issue trackers › Issue tracker, or Hook scripts outside a repository |

    Without `/page:`, or with an unknown id, the dialog opens as today: Git › Config values inside
    a repository, else General › Language and theme. The new ids (`gitexe`, `avatars`,
    `describe`, `revgraph`, `commitdlg`, `actionlog`) work with `/page:` too.

### 3. Hidden options and removed pages

13. An option marked unavailable is not shown on its section. Today these are: "Automatically
    check for newer versions every week" (`VersionCheck`), "Hide unchanged refs in Ref Compare
    List", "Disable sounds", "Use auto-completion of file paths and keywords", "Timeout in seconds
    to stop the auto-completion parsing", Project rules' "Language:", "Char position where to show
    a border line in commit text boxes: Border:" and "Overlay Icon:", and "Authentication data"
    on Saved data outside Windows. The rule follows the `unavailable` flag, so an option that is
    later marked or unmarked follows it.
14. The pages Credential, Issue Tracker Integration and Icon Set are removed from the dialog.
15. An Advanced value KoopaGit does not read is not shown on the Advanced section.
16. Their stored values stay in `settings.ini`, and KoopaGit does not change them.
17. Search still finds them (point 26).

### 4. Explanations

18. Every setting a person can change has an explanation of one or two sentences, at most 200
    characters, shown under its label in muted text (12 px, `Theme.muted`). This covers check
    boxes, tri-state boxes, text, number, multi-line, combo, radio and colour rows, and each
    Saved data "Clear" row. A radio row or a path field without a label of its own (the program
    choice of Diff viewer, Merge tool and Alternative editor) takes its explanation from its
    group. Group headings, notes and the "Browse...", "..." and remote and hook editor buttons
    have none. The other buttons may have one, and do where the label does not say what happens
    (for example "Re-run First Start Wizard" and "Show Environment Variables").
19. Each shown Advanced value has an explanation too, under its name.
20. The explanations say what the setting changes for the person, in plain words, and the
    default when the label does not make it clear. They are written from TortoiseGit's settings
    help (`doc/source/en/TortoiseGit/tgit_dug/dug_settings*.xml` upstream) and from what KoopaGit
    does with the value, as `docs/divergences.md` records it. Where KoopaGit does something other
    than TortoiseGit, the explanation says what KoopaGit does.
21. These explanations matter most and must answer the person's question in full: the context
    menu (part 6); the config source and save-to row (point 37); Icon overlays and its Status
    cache choices; the Hook scripts fields; and the Advanced values.
22. Each category has the one-line description of point 8 under its name.

### 5. Search

23. Typing in the search field searches at once, with each change of the text. With text in the
    field, the right side shows a list of results in place of the category page. The sidebar
    stays as it was. A "×" button in the field clears it. With an empty field, the category page
    shows again, scrolled where it was.
24. A result matches when every word of the search text appears in the result's text, in any
    order, without regard to case. The result's text is its label, its explanation, its category
    and section titles and its settings key.
25. These are searched:
    - each section (its title and description), which opens at the section's top;
    - each option with a label, and each group heading;
    - each context menu entry, with its label (without `&`) and its help text from `TABLE`;
    - each Advanced value, by its name and explanation;
    - each Saved data row and each button with a label other than "Browse..." and "...";
    - the hidden options and removed pages of part 3 (point 26).
    Options that are not built on this machine or here (Windows-only options outside Windows, the
    Remotes and Issue tracker sections outside a repository) are not searched.
26. A hidden option, hidden Advanced value or removed page is listed with the badge
    "Not available in KoopaGit". Its location is the place TortoiseGit shows it (for example
    "Commit › Commit dialog" for "Use auto-completion of file paths and keywords", and "Git" for
    Credential). Its explanation says what it does in TortoiseGit, and why KoopaGit has no use
    for it, from the "Options KoopaGit does not use" and "Stub pages" rows of
    `docs/divergences.md`. It is drawn at 60 % opacity, and it cannot be chosen.
27. A result row shows the label in semi-bold, the explanation under it, and the location under
    that as "Category › Section", in muted text. When the setting has a settings key, the key
    follows the location in a monospace font: "Log › Avatars · EnableGravatar". The words that
    match are drawn on `Theme.pending` in the label and the explanation.
28. Results are ordered: first those whose label matches every word, then the others. Within
    each group, they follow the order of the dialog (categories, sections, options).
29. Above the list, a muted line says "<n> settings match “<text>”." With no match, it says
    "No settings match “<text>”." and the list is empty.
30. Choosing a result (a click, or Enter on the selected result) clears the search field and
    opens the result's category. The page scrolls so that the setting's row is in view, near the
    top, and the row is drawn on `Theme.highlight` for 1.5 seconds. The focus moves to the
    setting's control, or to the section's first control for a section result.
31. The first result that can be chosen is selected while the text changes. Up and Down in the
    search field move the selection between results that can be chosen, skipping those that
    cannot.

### 6. The context menu section

32. File manager › Context menu replaces the Context Menu and Context Menu 2 pages. The card
    has, from the top:
    - The heading "Context menu".
    - The description: "When you right-click a file or folder in the file manager, KoopaGit adds
      its entries to that menu. Most entries sit in a KoopaGit submenu, so the menu stays short."
      The words "file manager" are "Explorer" on Windows, "Finder" on macOS and "the file
      manager" on Linux.
    - A muted legend: "Top level: the entry sits directly in the menu, not in the KoopaGit
      submenu. Only with Shift: the entry shows only when you hold Shift while you right-click."
    - A table with the columns "Entry", "Top level" and "Only with Shift". It has one row per entry
      of `settings_entries()`, in the same order. "Top level" is the bit in
      `ContextMenuEntries`/`ContextMenuEntriesHigh` (today's Context Menu page). "Only with
      Shift" is the bit in `ContextMenuExtEntriesLow`/`ContextMenuExtEntriesHigh` (today's
      Context Menu 2 page). The defaults stay as they are.
    - A "Restore Default" button under the table. It sets both masks back to their defaults.
    The entry's help text from `TABLE` shows as a tooltip on its name.
33. Beside the table, on the right, 240 px wide, is a preview of the menu. Its heading is
    "Preview", and under it in muted text: "The menu for a changed file in a repository on branch
    main, with the choices on the left, saved or not." The preview draws two greyed file manager
    entries ("Open" and "Copy"), a separator, then KoopaGit's top-level entries, then a "KoopaGit
    ▸" row, and under it, set off to the right, the submenu's entries with their separators.
    Labels are shown without `&`. Under the preview is a check box "Show the menu as with Shift
    held". It adds the Shift state to the preview's selection and is not saved.
34. The preview is built by `koopagit_shell::menu::build` from a fixed sample selection and the
    unsaved masks. The sample selection is one file, `README.md`, in a repository on branch
    `main`, tracked and changed (the flags `INGIT | ONLYONE`, plus `EXTENDED` while the Shift box
    is ticked). The preview changes at once when a box in the table changes, and after "Restore
    Default".
35. Under the context menu card, a second card holds the other options of today's Context Menu
    page: "Hide Menus for unversioned paths" and "Do not show the context menu for the following
    paths:", with explanations.
36. "Select/deselect all" is removed. With two columns, one button cannot say which column it
    changes.

### 7. Config levels

37. A section with a config source (Config values, Project rules, Issue tracker) shows the
    "Config source:" radios and the "Save to:" combo at the top of its card, as today, with the
    same levels and rules. Under them is a muted sentence:
    "Git reads each value from several files. Effective shows the value git uses. Local is this
    repository's .git/config, Project is the .tgitconfig file in the repository, Global is your
    own config for every repository, and System applies to every user of this computer. Your
    changes are saved to the file chosen in Save to."
    The Project sentence is left out on Config values, which has no Project level.
38. Each category has at most one section with a config source, and at most one section with a
    side list (Remotes or Hook scripts). The Remote and Hook lists sit at the left of their
    card, 160 px wide, beside the fields, as today.
39. Switching the level discards unsaved edits of that section, as today. Switching the category
    keeps every unsaved edit, as switching pages does today.

### 8. Keyboard

40. When the dialog opens, the sidebar's category list has the focus, as the page tree has
    today. Up, Down, Home and End move between categories.
41. Ctrl+F (Cmd+F on macOS) moves the focus to the search field from anywhere in the dialog.
42. In the search field:
    - Down and Up move the selected result (point 31).
    - Enter opens the selected result (point 30). With an empty field, or with no result that can
      be chosen, Enter is OK, as in other fields.
    - Escape clears a field with text in it. With an empty field, Escape is Cancel.
43. Ctrl+Tab and Ctrl+PgDn go to the next category, and Ctrl+Shift+Tab and Ctrl+PgUp to the
    previous one, cycling at the ends. They work from any control, as today. While results show,
    they clear the search first.
44. Alt+A is Apply on every category. Today the Context Menu page gives it to "Select/deselect
    all", which is removed (point 36).
45. Tab moves from the search field to the category list, then through the page's controls in
    order, then to OK, Cancel and Apply. Space toggles a check box in the context menu table.
46. Clicking a section in the sidebar moves the focus to the category list, as a click on a
    category does.

### 9. What stays the same

47. The keys written to `settings.ini` and to git config, their defaults, and when they are
    written. OK saves and closes. Apply saves and stays. Cancel closes without saving. The
    questions in the notice bar (tag fetch, overwrite, save-to) stay as they are.
48. The Remote and Hook editors, the Bugtraq Regex Tester, Saved data's "Clear" and its counts,
    the config file buttons and every other button keep their actions.
49. The launcher's `settings` command and its arguments.

## Design

- **`crates/koopagit-dialogs/src/settings/pages.rs`.**
  - A `Category { id: &'static str, label: &'static str, description: &'static str }` and
    `pub fn categories() -> &'static [Category]` with the eleven categories in order.
  - `Page` is now one section. It drops `depth` and gains `category: usize` (an index into
    `categories()`), `description: &'static str` (empty for none) and `aliases: &'static [&str]`
    (the extra `/page:` ids of point 12). `pages(env)` returns the sections in dialog order:
    category by category, sections in the order of point 8. `Special::Stub` is removed. The
    checklist pages become one `Special::ContextMenu` section.
  - `Opt` gains `help: &'static str` and a builder `fn help(mut self, text: &'static str) -> Self`.
    `AdvEntry` gains `help: &'static str`.
  - The page builders are split where point 8 splits a page (`dialogs1` gives Commit list,
    Avatars and Describe; `colors1` gives File status colours and Revision graph colours;
    `dialogs2` gives Commit dialog and Progress and other dialogs; `general` gives Language and
    theme and Git program; `saved_data` gives Saved data and Action log). Colors 2 and Colors 3
    build one section.
  - `pub const REMOVED_PAGES: &[Removed]`, with `Removed { label, category, section, help }`,
    lists Credential, Issue Tracker Integration and Icon Set for search.
  - `default_page(pages, requested, in_repo)` matches `id` and then `aliases`. `bugtraq` falls
    back to `hooks` when `bugtraqconfig` is not built.
- **`crates/koopagit-dialogs/src/settings/search.rs`** (new, pure, no Slint):
  - `pub struct Entry { label, help, location, key, target: Target, available: bool }` with
    `Target::Section(usize)`, `Target::Option(usize, usize)` (section, option),
    `Target::MenuEntry(usize)` (row of the table), `Target::Advanced(usize)` and `Target::None`.
  - `pub fn index(pages: &[Page], env: &Env) -> Vec<Entry>`, built once when the dialog opens,
    from point 25.
  - `pub fn search(index: &[Entry], text: &str) -> Vec<Hit>`, where `Hit` is the entry's index
    and the matched ranges in the label and the help, ordered as point 28 says. An empty or
    blank text gives no hits.
- **`crates/koopagit-dialogs/src/settings/mod.rs`.**
  - `State.current` becomes the current category. `show_category(c)` fills each of its sections
    the first time, by today's `show_page` rules for each section.
  - `rows()` gives the rows of every section of the current category, in order, without the
    unavailable options. A `row_map: Vec<(usize, usize)>` maps a row index to (section, option),
    and the edit callbacks use it. The rows of a section with a config source use that
    section's `GitPage`.
  - Each `OptRow` gains `section: int` (index in the category), `help: string` and
    `highlight: bool`. A `SectionRow { title, description, kind }` model lists the category's
    sections. `kind` says which part the card draws: plain, config source, side list, context
    menu or advanced.
  - The context menu: `menu_rows()` gives a `MenuRow { label, help, top, shift }` per entry, from
    both masks. `menu_preview(shift: bool)` calls `koopagit_shell::menu::build` and returns the
    top-level labels and the submenu labels (a separator is an empty string). The callbacks
    `menu-top-toggled(int, bool)`, `menu-shift-toggled(int, bool)`, `menu-restore-default()` and
    `menu-preview-shift(bool)` replace the checklist callbacks.
  - Search: `search-edited(string)` fills `results: [ResultRow]`; `result-chosen(int)` opens the
    target (point 30) and sets `jump-row`. The keys of point 42 are handled in Slint, which calls
    these callbacks.
  - `RestoreDefaults` uses the section the button sits in, not the current page.
- **`crates/koopagit-shell/src/menu.rs`.** `settings_entries()` returns
  `(bit, label, help)`. Its existing callers change with it. `build`, `Selection` and
  `MenuSettings` stay as they are.
- **`crates/koopagit-ui/ui/settings.slint`.** Rebuilt for parts 1 to 8. The `TreeRow` model
  becomes `categories: [string]` and `sections: [SectionRow]`. The card loop draws each section,
  and inside it the rows whose `section` matches. The existing row kinds keep their controls,
  with the explanation under the label. New properties: `search-text`, `results`,
  `result-index`, `searching`, `jump-row`, `menu-rows`, `preview-top`, `preview-sub`,
  `preview-shift` and `file-manager` (the name in point 32). The callbacks `page-selected(int)`
  becomes `category-selected(int)`, and `section-clicked(int)` scrolls in Slint. Scrolling to a
  row or a section sets the scroll view's `viewport-y` from the element's position. A `Timer`
  clears `highlight` after 1.5 seconds. Small components (the card, the search field, the result
  row, the menu preview) live in the same file. The tooltip uses Slint's `Tooltip`, as
  `diffpane.slint` does.
- No change to `theme.slint`: every colour comes from an existing token (`side-bg`, `surface`,
  `border`, `panel-radius`, `selection`, `accent`, `muted`, `highlight`, `pending`, `disabled`).
- No change to the launcher, the shell extensions, the settings file format or git config
  handling.

## Docs

- `docs/divergences.md`, "Settings dialog":
  - A new first row, "Layout": TortoiseGit has a tree of numbered property pages in
    `CSettings::AddPropPages` order. KoopaGit has a sidebar with a search field and eleven
    categories by purpose, sections as cards, an explanation under every setting, a search across
    all settings, and the context menu table with a preview. `/page:` takes upstream's ids.
    Reason: the user asked for it (#204).
  - "Stub pages": the pages are removed; search lists them as "Not available in KoopaGit".
  - "Options KoopaGit does not use": they are hidden; search lists them with the badge. The
    list of options in the row stays.
  - "Advanced": only the values KoopaGit reads are shown; search lists the others.
  - "Small UI differences": "Select/deselect all" is removed; the config levels are explained in
    the section.
  - Every other row that names a page that was renamed, merged or split (for example "Context
    Menu settings page", "Colors 1", "Dialogs 1", "Diff Viewer page", "TortoiseGitBlame and
    TortoiseGitUDiff settings pages") names the new category and section.
  - The keyboard row of "Settings" (Ctrl+Tab walks the flat page list): Ctrl+Tab walks the
    categories; Ctrl+F (Cmd+F) goes to the search field; Alt+A is always Apply.
- `CHANGELOG.md`, under `[Unreleased]`, `### Changed`: one entry saying that the Settings dialog
  has a new layout: categories by purpose, a search field, an explanation under every setting,
  and one context menu table with a preview of the menu.
- `docs/spec/` describes TortoiseGit and does not change.

## Tests

- `pages.rs`:
  - Section ids and aliases are unique. Every section's category exists, and every category has
    at least one section, with and without a repository, on Windows and elsewhere.
  - Each category has at most one section with a config source and at most one with a side
    list.
  - `default_page` for each upstream id of today's dialog (`main`, `look`, `extmenu`, `dialog`,
    `dialog2`, `dialog3`, `color1`, `color2`, `color3`, `alternativeeditor`, `gitconfig`,
    `gitremote`, `gitcredential`, `hooks`, `bugtraq`, `bugtraqconfig`, `overlay`, `overlays`,
    `proxy`, `smtp`, `diff`, `merge`, `save`, `blame`, `udiff`, `advanced`) gives the section of
    point 12, in and outside a repository. Without `/page:` and with an unknown id it gives
    Config values in a repository and Language and theme outside one.
  - Nothing is lost: a list of every `(store key, label)` pair the pages save today, taken from
    `main` before the change and written into the test, is still saved by some section.
  - Every settable option of point 18 and every shown Advanced value has a non-empty help text of
    at most 200 characters. Every removed page and every unavailable option has one too.
- `search.rs`:
  - Words match in any order and without regard to case. A word that matches nothing gives no
    hits. An empty or blank text gives no hits.
  - A match by settings key (`EnableGravatar`) and by section title (`avatars`) finds the option.
  - Label matches come before other matches; within each, dialog order.
  - "auto-completion" finds the hidden option as not available. "credential" finds the removed
    Credential page as not available.
  - A context menu entry is found by its help text ("stash").
  - Windows-only options are not in the index outside Windows. Remotes is not in the index
    outside a repository.
- `mod.rs`:
  - The rows of a category hold no unavailable option. An edit of a row in the second section of
    a category writes the right key.
  - Restore Default in Graph colours removes the Colors 2 and Colors 3 keys and keeps the File
    status colours. Restore Default in File status colours keeps "Dark theme".
  - The context menu: ticking "Top level" for Pull puts "Git Pull..." in the preview's top
    level, before saving. Ticking "Only with Shift" for an entry hides it from the preview, and
    the Shift box shows it again. Restore Default gives back both default masks. Apply writes
    the four mask keys as today.
  - Choosing a search result opens its category and sets `jump-row` to its row.
  - The existing tests (round trips, git scopes, remotes, hooks, Advanced, Saved data, logregex,
    system config) pass with sections in place of pages.
- `crates/koopagit-dialogs/tests/settings_readers.rs` passes as it is, or with the page id
  changes only.
- `crates/koopagit-dialogs/tests/keyboard_misc.rs`: the Settings tests use categories. New
  tests: Ctrl+F puts the focus in the search field; Escape clears a non-empty field and, on an
  empty one, is Cancel; Enter in the field with a result calls `result-chosen`; Alt+A is Apply
  with the context menu section shown; Ctrl+Tab from the search field moves the category and
  clears the field.

The look is checked by rendering the dialog with `KOOPAGIT_SNAPSHOT=<png>` in Classic, Light and
Dark (`KOOPAGIT_THEME`): the Log category, a search with results, File manager with the preview,
and Git with the config levels, at 860 × 640 px and at 640 × 480 px.

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass on the
workspace.

## Chosen sketches

- **How is the dialog laid out?** Chosen: a sidebar of categories
  (`.breeze/input/sketches/c86b8079-6444-458e-867e-b51f7c00e069.html`). The build takes the
  arrangement: the search field on top of the sidebar, the categories under it, the selected
  category's sections indented under it with the current one in the accent colour, and on the
  right the category's title, its description and its sections as cards, with the explanation
  under each label. It departs from the sketch in three places. The sketch lists four Log
  sections, and the spec has five (Revision graph colours is its own section, point 8). The
  sketch's labels are shortened, and the build keeps today's labels (point 8). The sketch's
  explanations are examples, and the build writes them as part 4 says.
- **How are the two Context Menu pages laid out and explained?** Chosen: one table and a preview
  (`.breeze/input/sketches/aed6f3ef-4315-4ba6-8bbf-a99f0d91537c.html`). The build takes the card
  with its description and legend, the table with the "Top level" and "Only with Shift" columns,
  the "Restore Default" button, and the preview at the right with the greyed file manager
  entries, the top-level entries, the opened KoopaGit submenu and the Shift box. It departs from
  the sketch in two places. The description names the platform's file manager instead of
  "Finder, Explorer or Nautilus" (point 32). Today's two other Context Menu options sit in a
  second card under the table (point 35), which the sketch does not show.

## To-dos

None.

## Decisions

### Decision 1: How is the dialog laid out?

- **A sidebar of categories.** Search on top of the sidebar. One category at a time on the
  right, with its sections as cards.
- **One long page.** Every category on one scrolling page, with a table of contents.
- **Tabs.** One tab per category across the top. Eleven tabs do not fit in one row.

**Recommended:** a sidebar of categories.
**Chosen:** a sidebar of categories, as the chosen sketch shows.
**Why:** it keeps today's left-hand navigation, which TortoiseGit users know, and shows a
manageable amount at a time. The owner chose it in the first round.

### Decision 2: How are the settings grouped into categories?

- **By what they are for.** Eleven categories: General, File manager, Log, Commit, Diff, merge
  and blame, Git, Hooks and issue trackers, Network and email, Dialogs, Saved data, Advanced.
- **Upstream's tree, with the numbered pages merged.** TortoiseGit's top-level pages and order.

**Recommended:** by what they are for.
**Chosen:** by what they are for.
**Why:** the issue asks that pages be "grouped and named by what they're for". A person looking
for a Log option looks under Log, not under "Dialogs 1". The owner chose it in the first round.

### Decision 3: How do search results appear?

- **A list of results.** The right side becomes a list. Each result shows its label, explanation
  and location. Choosing one opens it.
- **Filter in place.** The sidebar and the pages show only what matches.

**Recommended:** a list of results.
**Chosen:** a list of results.
**Why:** the issue asks that results show which page each match is on and that choosing one
jumps to it. A list does both, and it can also show what KoopaGit does not have (Decision 6). The
owner chose it in the first round.

### Decision 4: How do the explanations of settings appear?

- **Help text under each setting**, always visible.
- **A tooltip on an ⓘ mark.**
- **A help strip at the bottom** for the setting under the pointer or with the focus.

**Recommended:** help text under each setting.
**Chosen:** help text under each setting.
**Why:** the explanation is seen without a search for it, and it is also what search matches
and shows. The owner chose it in the first round. In the context menu table, the entry's help
shows as a tooltip, since the chosen sketch keeps the table's rows to one line (point 32).

### Decision 5: How are the two Context Menu pages laid out and explained?

- **One table and a preview.** A "Top level" and an "Only with Shift" box per entry, and a preview
  of the menu that follows the unsaved choices.
- **One table with explanations**, without a preview.
- **Two explained lists**, today's two pages as two sections.

**Recommended:** one table and a preview.
**Chosen:** one table and a preview, as the chosen sketch shows.
**Why:** the user asked what the context menu settings do. The preview shows it directly. It
costs little, because `koopagit_shell::menu::build` already builds the menu from the masks. The
owner chose it in the first round.

### Decision 6: How do options KoopaGit does not use, and the empty pages, appear?

- **Hidden, and search still finds them**, with the badge "Not available in KoopaGit".
- **Folded at the end of each section**, disabled.
- **As today**: disabled in place, and the empty pages stay.

**Recommended:** hidden, and search still finds them.
**Chosen:** hidden, and search still finds them.
**Why:** the spec of 2026-12-10 (`settings-wire-or-hide-the-options-nothin`, Decision 4) kept
them disabled so that pages matched upstream's layout. The pages no longer match upstream, and
the issue asks to decide this again. Search keeps the reason findable for a TortoiseGit user. The
owner chose it in the first round.

### Decision 7: How is a category's state held in the code?

- **A section is today's `Page`.** Each section keeps its own `GitPage`, special and options. A
  category is a list of sections. The UI draws all of a category's sections, and a row map turns
  a row index into (section, option).
- **A category is the new page.** Merge the sections' options into one page per category, and
  give options their own section label.

**Recommended:** a section is today's `Page`.
**Chosen:** a section is today's `Page`.
**Why:** the config source state, the side lists, Restore Default and the tests all work per
page today. Keeping them per section changes the least. A category with two config sections
would need two config rows in the UI, and point 38 keeps that to one per category.

### Decision 8: Where is the search done?

- **In Rust**, in a pure `search.rs` module, with results sent to Slint as a model.
- **In Slint**, filtering a model of every entry.

**Recommended:** in Rust.
**Chosen:** in Rust.
**Why:** matching words, ordering by label match and marking matched ranges are simple to test
in Rust and awkward in Slint. The index has a few hundred entries, so each keystroke is fast.

### Decision 9: What does the context menu preview show?

- **A fixed sample: one changed file in a repository on `main`**, with a box to show it as with
  Shift held.
- **A choice of samples** (a file, a folder, a folder outside a repository).

**Recommended:** a fixed sample with the Shift box.
**Chosen:** a fixed sample with the Shift box.
**Why:** a changed file is the most common right-click, and it shows both the top-level and the
submenu entries. A choice of samples adds a control that few people need.

### Decision 10: What happens to "Select/deselect all"?

- **Remove it.** Alt+A is always Apply.
- **One button per column.**
- **Keep one button for the "Top level" column.**

**Recommended:** remove it.
**Chosen:** remove it.
**Why:** with two columns, one button cannot say which column it changes, and two more buttons
crowd the card. The chosen sketch has only "Restore Default". Removing it also gives Alt+A back
to Apply on every category.

### Decision 11: Where does the keyboard focus start, and what do the keys do in the search field?

- **The category list has the focus.** Ctrl+F goes to the search field. In the field, Up and Down
  move through results, Enter opens one, and Escape clears the field before it cancels.
- **The search field has the focus** when the dialog opens.

**Recommended:** the category list has the focus.
**Chosen:** the category list has the focus.
**Why:** it keeps today's keyboard behaviour (the page tree has the focus, and the arrows move
between pages) and its tests, as the issue asks. Ctrl+F is the usual key for search. Escape
first clears the field, so a person does not lose unsaved edits by clearing a search.

### Decision 12: How long are the explanations, and where do they come from?

- **One or two sentences, at most 200 characters, from TortoiseGit's settings help and KoopaGit's
  behaviour**, checked by a test.
- **Free length**, with longer help for some settings.

**Recommended:** at most 200 characters, from upstream's help and KoopaGit's behaviour.
**Chosen:** at most 200 characters, from upstream's help and KoopaGit's behaviour.
**Why:** text under every setting makes the pages long, so each one must be short. The limit
keeps them to one or two lines at the default width. Upstream's help is the reference, and
`docs/divergences.md` says where KoopaGit differs.
