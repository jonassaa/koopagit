# Update repository URLs after move from ClaveConsulting/koopagit to jonassaa/koopagit

Issue: #171

## Goal

The repository moved back from `github.com/ClaveConsulting/koopagit` to
`github.com/jonassaa/koopagit`. The git remote already names the new home. Every live link in the
tree that points at the repository points at `jonassaa/koopagit` again: the CI badge, the install
one-liners, the URLs the installers clone and download from, the defaults `koopagit update` uses,
the issue and security links, the changelog links and the crate metadata.

GitHub redirects the old URLs today. A redirect stops working as soon as someone creates a new
`ClaveConsulting/koopagit`, and `install.sh`, `install.ps1` and `koopagit update` download from the
URLs written in the tree.

This reverses the move in `docs/superpowers/specs/2026-12-09-update-repository-urls-after-move-from-j-design.md`.
That spec, and every other spec and plan under `docs/superpowers/`, stays as it is: they record
what was decided at the time.

## Changes

Replace the owner `ClaveConsulting` with `jonassaa` in each repository URL below. Keep the rest of
each URL (scheme, host, path, `.git` suffix, `main` branch) exactly as it is.

| File | Line | What |
| --- | --- | --- |
| `Cargo.toml` | 10 | `repository = "https://github.com/jonassaa/koopagit"` (the crates use `repository.workspace = true`, so they follow) |
| `CHANGELOG.md` | 62, 63 | `[Unreleased]` compare link and `[0.1.0]` release link |
| `README.md` | 3 | CI badge image and its link |
| `README.md` | 30, 37 | `install.sh` and `install.ps1` one-liners |
| `README.md` | 41, 107 | Releases page links |
| `README.md` | 148, 149, 153, 154 | `--check` / `--uninstall` and `-Check` / `-Uninstall` one-liners |
| `README.md` | 185 | "open an issue" link |
| `README.md` | 201 | `git clone` URL |
| `install.sh` | 21, 31, 32 | usage comment, `REPO_URL` and `RELEASES_URL` |
| `install.ps1` | 18, 82 | usage comment and `$ProjectUrl` (`$RepoUrl` and `$ReleasesUrl` are built from it) |
| `SECURITY.md` | 10 | private vulnerability reporting link |
| `.github/ISSUE_TEMPLATE/config.yml` | 4 | security advisories URL |
| `.github/ISSUE_TEMPLATE/parity.yml` | 9 | link to `docs/divergences.md` |
| `crates/koopagit-proc/src/update.rs` | 30, 38, 40 | `REPO_URL`, `INSTALL_SH_URL` and `INSTALL_PS1_URL` |
| `crates/koopagit-proc/src/update.rs` | about 1034, 1035 | the expected URLs in the test `the_installer_urls` |
| `crates/koopagit-proc/src/update.rs` | about 1153 | the expected fallback URL in the test of `find_source` |
| `scripts/testdata/CHANGELOG.md` | 29, 30 | the link lines of the release-notes fixture |

Line numbers are those on `main` at the time of writing. The build matches on the URL text, not on
the line number.

The tests in `update.rs` keep the URL as a literal string, as they do today. They are changed in
the same commit as the constants, so `cargo test` passes before and after.

The fixture's link lines only mark where the last section ends. `scripts/test-release-notes.sh`
never compares them, so its results do not change.

**Leave alone:**

- Every file under `docs/superpowers/`.
- `CODE_OF_CONDUCT.md:40`, which already links the maintainer's profile, `https://github.com/jonassaa`.
- The workflow files under `.github/workflows/`. They name the repository only through
  `$GITHUB_REPOSITORY`, so they follow the move without a change.

**Installations that exist today.** A KoopaGit built before this change keeps the old URLs in
`koopagit update`, and a build-from-source folder keeps its old `origin`. Both keep working while
GitHub redirects the old URLs. The next `koopagit update` runs the installer from `main`, which
then names the new URLs. The spec does not rewrite the `origin` of existing folders.

**Done when:**
`grep -rIn -i claveconsulting . --exclude-dir=target --exclude-dir=.git --exclude-dir=.breeze --exclude-dir=superpowers`
prints nothing. `cargo fmt --all --check`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`
and `scripts/test-release-notes.sh` pass.

## To-dos

- Check that private vulnerability reporting is turned on for `jonassaa/koopagit` (Settings, then
  Code security, then Private vulnerability reporting). A setting may not carry over when a
  repository moves between an organization and a user account. Who: repo-admin. Due: after merge.
  Until it is on, the security links in `SECURITY.md` and the issue chooser lead to a page that
  does not accept reports.

## Decisions

### Decision 1: How is the owner written?

- **`jonassaa`.** The account name as GitHub shows it, as the git remote and the issue write it.
- **Another spelling, such as `JonasSaa`.** GitHub URLs are case-insensitive, so it would work.

**Recommended:** `jonassaa`.
**Chosen:** `jonassaa`.
**Why:** the issue asks for this spelling, and it matches the git remote and
`CODE_OF_CONDUCT.md:40`.

### Decision 2: Does the change get a CHANGELOG entry?

- **No entry; update only the link lines.** The two links at the end of the file name the new
  owner.
- **Add a "Changed" line under `[Unreleased]`.** Records the move for readers.

**Recommended:** no entry.
**Chosen:** no entry.
**Why:** a move changes nothing a user installs or runs, since GitHub redirects the old URLs, and
the earlier move got no entry either.

### Decision 3: Is the fixture in `scripts/testdata/` changed too?

- **Change it.** Its two link lines name `jonassaa/koopagit`, like the real changelog.
- **Leave it.** It is test data, and its URLs are never compared.

**Recommended:** change it.
**Chosen:** change it.
**Why:** the issue's check is that `grep -ri claveconsulting` outside `docs/superpowers/` prints
nothing, and the fixture is meant to look like the real changelog.

### Decision 4: Is a test added that fails on the old URL?

- **No test; the grep in "Done when" is the check.** A one-time change.
- **A test that scans the tree for `ClaveConsulting/koopagit`.** Guards against copied old links.

**Recommended:** no test.
**Chosen:** no test.
**Why:** the existing tests in `update.rs` already pin the three URLs `koopagit update` uses, and a
test that reads files across the repository would be the only one of its kind in the workspace.
