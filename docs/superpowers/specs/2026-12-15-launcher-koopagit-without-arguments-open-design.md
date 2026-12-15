# Launcher: `koopagit` without arguments opens the Log window

Issue: #176

## Goal

Running `koopagit` (or `koopagit-proc`) with no arguments at all, in a folder inside a git
repository, opens the Log window of that repository. It behaves exactly as `koopagit log` does
there. Outside a repository, it prints the usage text to the terminal, as it does today.

This departs from TortoiseGit on purpose, at the user's request, and is recorded in
`docs/divergences.md`.

## What is there today

- `crates/koopagit-proc/src/main.rs`, `main`: the arguments go to `cli::is_upstream_syntax`. An
  empty list is not upstream syntax, so it goes to `cli::parse`.
- `crates/koopagit-proc/src/cli.rs`, `command`: the clap command has `subcommand_required(true)`
  and `arg_required_else_help(true)`. With no arguments, clap prints the help text and exits with
  status 2. No window opens.
- The issue says the argument-less launcher opens About. That is TortoiseGitProc's behaviour and
  KoopaGit's behaviour for an unknown or missing `/command:` name (`Lookup::About` in `lookup`).
  The empty command line itself prints usage today, as the "Subcommand syntax" row of
  `docs/divergences.md` says ("No arguments prints usage").
- `koopagit log` with no path probes the current folder (`probe_paths`), finds a working tree or
  a bare repository with `Repo::discover_including_bare` (`Needs::WorkingTreeOrBare`), and shows
  "No valid git repository found." when there is none.
- Without `/wait`, the launcher starts a copy of itself with the invocation and `/wait`
  (`detach::detach`). The copy inherits the current folder.
- Nothing in the tree starts the launcher with no arguments. The Start Menu shortcuts pass
  `/command:settings` and `/command:about` (`install.ps1`). The macOS app's main executable is
  `KoopaGit`, not `koopagit-proc`. The shell extensions always pass a command.

## Behaviour

1. **No arguments, inside a repository.** When the argument list is empty and the current folder
   is inside a working tree or a bare repository (the same rule as `koopagit log`), the launcher
   runs as if it had been given the single argument `log`. Everything after that is the
   `koopagit log` path: the launcher starts a copy of itself with `/command:log /wait`, the
   terminal gets its prompt back at once, and the copy runs the git checks and opens the Log of
   the repository that contains the current folder.
2. **No arguments, outside a repository.** When the argument list is empty and no repository is
   found, nothing changes: clap prints the help text to the terminal and the launcher exits with
   status 2.
3. **Every other command line is unchanged.** This includes:
   - `/command:` missing or naming an unknown command, which still opens About (`lookup`);
   - a reserved name, which still shows "Command not implemented" and then About;
   - `-h`, `--help`, `help`, `-V`, `--version` and usage errors, which still print to the
     terminal;
   - `koopagit --wait` with no command, which is not an empty argument list and still prints
     clap's usage error.
4. **Help text.** The clap help text (`after_help` in `cli::command`) gains one paragraph, before
   the line about `koopagit help <command>`:
   `Run 'koopagit' without arguments inside a repository to open its log.`
   Outside a repository this is the text a person sees after running `koopagit` alone, so it
   tells them what the bare command does.

## Design

- In `crates/koopagit-proc/src/main.rs`, a small function decides the effective arguments before
  syntax detection:

  ```rust
  /// The arguments the launcher runs with: `log` for an empty command line
  /// inside a repository, else `args` unchanged.
  fn effective_args(args: Vec<OsString>, in_repository: impl FnOnce() -> bool) -> Vec<OsString>
  ```

  It returns `vec!["log".into()]` when `args` is empty and `in_repository()` is true, and `args`
  otherwise. It calls `in_repository` only when `args` is empty, so a normal command line never
  pays for a repository search in the parent process.
- `main` calls it first, with a closure that takes the current folder
  (`std::env::current_dir()`, falling back to `.` as `main` does today) and returns
  `Repo::discover_including_bare(&cwd).is_ok()`. The rest of `main` uses the returned arguments,
  so the subcommand parser, the detached copy and the Log command see an ordinary `koopagit log`.
- The check runs in the parent process, before the launcher detaches. It must: the parent is the
  only process with the terminal, so only it can print the usage text when no repository is
  found.
- No change in `koopagit-core`, `koopagit-dialogs` or the shell extensions.

## Docs

- `docs/divergences.md`, the "Subcommand syntax" row: replace "No arguments prints usage." with
  "No arguments opens the Log of the repository that contains the current folder, as
  `koopagit log` does, and prints usage outside a repository." In the reason column, add that the
  argument-less Log was added at the user's request (#176), because the Log is what a person
  usually wants when typing the bare command in a repository. The TortoiseGit column already says
  that no arguments shows the About dialog upstream.
- `README.md`, "Using KoopaGit": add `koopagit` as the first line of the example block, with the
  comment `# the log of the repository you are in`.

## Tests

In the `#[cfg(test)]` module of `crates/koopagit-proc/src/main.rs`:

- `effective_args` with an empty list and `in_repository` returning true gives `["log"]`.
- `effective_args` with an empty list and `in_repository` returning false gives an empty list.
- `effective_args` with a non-empty list (`["commit"]`, and `["/command:about"]`) returns it
  unchanged and never calls `in_repository` (the closure panics if it is called).
- `cli::parse(["log"])` builds an invocation whose command is `log` and which has no path, so the
  Log probes the current folder. Add this to `cli.rs`'s tests if no existing test already covers
  it.
- In `cli.rs`'s tests: `command().render_long_help().to_string()` contains the new paragraph.

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass on the
workspace.

## To-dos

None.

## Decisions

### Decision 1: What does `koopagit` without arguments do outside a repository?

- **Print the usage text, as today.** The parent process prints clap's help and exits with
  status 2. No window opens.
- **Open About.** Matches TortoiseGitProc's argument-less behaviour.
- **Show "No valid git repository found."** What `koopagit log` shows outside a repository, in a
  message box from the detached copy.

**Recommended:** print the usage text, as today.
**Chosen:** print the usage text, as today.
**Why:** a person who types `koopagit` alone is at a terminal, and the usage text tells them
what they can run. It is today's behaviour, so nothing changes outside a repository, and the new
help paragraph explains why no Log opened. About says nothing useful there, and the message box
opens a window for what is only a typing mistake.

### Decision 2: Which command lines count as "without arguments"?

- **Only an empty argument list.** `koopagit --wait` and every other command line keep their
  behaviour.
- **An empty list, or only global options such as `--wait`.** `koopagit --wait` would also open
  the Log.

**Recommended:** only an empty argument list.
**Chosen:** only an empty argument list.
**Why:** the issue asks to change only the truly argument-less case, and `koopagit log --wait`
already covers the other.

### Decision 3: Which repository does the bare command open?

- **The same rule as `koopagit log`.** A working tree or a bare repository found from the current
  folder (`Repo::discover_including_bare`).
- **Working trees only.** `Repo::discover`; a bare repository prints usage.

**Recommended:** the same rule as `koopagit log`.
**Chosen:** the same rule as `koopagit log`.
**Why:** the bare command is meant to be `koopagit log`. Using a different rule in the parent
would print usage in a bare repository where `koopagit log` works.

### Decision 4: Where does the switch to `log` happen?

- **Rewrite the argument list to `["log"]` at the start of `main`.** Detaching, `/wait`, the git
  checks and the Log all run the existing `koopagit log` path.
- **Remove `arg_required_else_help` and handle the empty case inside clap.** The parser would
  need a default subcommand, and the repository check would move into `cli.rs`.

**Recommended:** rewrite the argument list at the start of `main`.
**Chosen:** rewrite the argument list at the start of `main`.
**Why:** it is one small function that can be tested without a repository, it keeps `cli.rs`
free of repository lookups, and it reuses the whole tested `koopagit log` path unchanged.
