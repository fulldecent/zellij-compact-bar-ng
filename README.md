# Zellij Compact Bar Next-Generation

[![Lint](https://github.com/fulldecent/zellij-compact-bar-ng/actions/workflows/lint.yml/badge.svg)](https://github.com/fulldecent/zellij-compact-bar-ng/actions/workflows/lint.yml) [![Build and test](https://github.com/fulldecent/zellij-compact-bar-ng/actions/workflows/build-test.yml/badge.svg)](https://github.com/fulldecent/zellij-compact-bar-ng/actions/workflows/build-test.yml)

A one-row replacement for Zellij’s `compact-bar`. Zellij, the session name, and the mode sit on the left. Ribbon tabs fill the middle. The key hints sit on the right, only as wide as they need to be.

Zellij Compact Bar Next-Generation offers:

* Zellij, then the session name, then the mode in the compact-bar colors
* Ribbon tabs from Zellij Tab Bar Next-Generation, including `+` and `← +N` / `+N →`
* Key hints from Zellij Status Bar Next-Generation, with no `Ctrl +` label and no Alt group
* A row that stays inside the terminal width

![Zellij, the session, the mode, ribbon tabs, and the key hints](screenshot.svg)

This is a [Zellij](https://zellij.dev/) plugin and supports Zellij 0.46 or newer.

## Upstream

This plugin compiles against `zellij-tile` 0.46.1 and `zellij-utils` 0.46.1. The stock compact bar it follows is Zellij 0.46.1, commit [`af1cb35679f933382fd846325babe1a080508c5c`](https://github.com/zellij-org/zellij/commit/af1cb35679f933382fd846325babe1a080508c5c), at [`default-plugins/bars`](https://github.com/zellij-org/zellij/tree/v0.46.1/default-plugins/bars/src/compact_bar). Current released Zellij is 0.46.1. Unreleased `main` is [`d4dbd0aa3d5de689b466cd35e05f78411162cee0`](https://github.com/zellij-org/zellij/commit/d4dbd0aa3d5de689b466cd35e05f78411162cee0).

A [Nerd Font](https://www.nerdfonts.com/) is required for the slants `` (U+E0BA) and `` (U+E0BC).

## Try it out

1. Select the latest wasm release and install to your plugins folder:

   ```sh
   name="com.github.fulldecent.zellij-compact-bar-ng.wasm"
   base="https://github.com/fulldecent/zellij-compact-bar-ng/releases/latest/download"
   mkdir -p ~/.config/zellij/plugins
   curl -fL -o ~/.config/zellij/plugins/"$name" "$base/$name"
   curl -fL -o ~/.config/zellij/plugins/"${name}.sigstore.jsonl" "$base/${name}.sigstore.jsonl"
   ```

   If you have the `gh` command, verify the file build attestation:

   ```sh
   gh attestation verify ~/.config/zellij/plugins/"$name" \
     -R fulldecent/zellij-compact-bar-ng \
     --bundle ~/.config/zellij/plugins/"${name}.sigstore.jsonl"
   ```

2. Start a new session (or tab if already in Zellij):

   ```sh
   zellij --layout-string 'layout {
       pane
       pane size=1 borderless=true {
           plugin location="file:~/.config/zellij/plugins/com.github.fulldecent.zellij-compact-bar-ng.wasm"
       }
   }'
   ```

   Grant `ReadApplicationState`, `ChangeApplicationState`, and `RunActionsAsUser` when Zellij asks. Click that row and press `y`.

3. Click a tab. Drag a tab left or right. Click `+`. Click a key hint. Double-click a tab to rename it, and double-click empty space to open a tab. Narrow the terminal and watch the hints shorten. The tab names stay whole until there is no hint left to shorten.

## Installation

Use [Try it out](#try-it-out) to download the plugin (this also confirms permissions).

Open your `~/.config/zellij/config.kdl` and replace the existing `compact-bar` line with:

```kdl
compact-bar location="file:~/.config/zellij/plugins/com.github.fulldecent.zellij-compact-bar-ng.wasm"
```

Quit and reopen Zellij to load your new compact bar.

If you already have `layouts/default.kdl`, keep `plugin location="compact-bar"` on that row.

To upgrade: repeat [Try it out](#try-it-out) > step 1, then start a new session.

## Usage

While using this session, try creating new tabs, renaming them and changing the width of your terminal emulator to experience the different available rendering.

Click a tab to switch to it. The switch waits until the double-click window has closed, so the second press still reaches that tab. Drag a tab left or right to move it. The move is `MoveTabToPosition`, the same action the Zellij 0.46.1 compact bar sends from `default-plugins/bars` (`src/tab_drag.rs` at tag v0.46.1). A narrow tab moves past a wide one only once the pointer has gone far enough that the dragged tab would stay under it. A release that did not move the tab leaves the click waiting, so a second press can still rename it. Once the drag requests a move, that wait is cancelled. Releasing an inactive tab then switches to it only after the tab is seen at the new position. Click `+` to open a tab. Double-click a tab to rename it. Double-click empty space on the row to open a tab. A key hint is not empty space and is not a drag handle. A grouped label and a shortened hint (`^G ...`) are part of that hint. An overflow chip (`← +N` or `+N →`) switches on the first click and is not a drag handle. Double-clicking it does not rename a hidden tab. `double_click_tab "none"` turns the rename off. `double_click_empty "none"` turns the new tab off. Any other value, or leaving the key out, keeps the action.

### Uninstall

Edit your `~/.config/zellij/config.kdl` again and replace the `compact-bar` line with:

```kdl
compact-bar location="zellij:compact-bar"
```

## Development

Thank you for taking an interest in improving Zellij Compact Bar Next-Generation.

You will need Git, your platform's native build tools and the Rust tooling described in [rust-toolchain.toml](rust-toolchain.toml). We recommend rustup to manage your rust tooling, but install it using your system package manager rather than the dangerous methods on the rustup website ([ref](#references)).

### Linux

On Ubuntu 22.04+ or Debian 12+:

```sh
sudo apt update
sudo apt install git build-essential rustup
```

On Fedora:

```sh
sudo dnf install git gcc rustup
```

If your distribution has no `rustup` package, follow [other rustup installation methods](https://rust-lang.github.io/rustup/installation/other.html).

### macOS

```sh
xcode-select --install
brew install git rustup
```

Homebrew's `rust` formula is a standalone compiler. It does not honor `rust-toolchain.toml`. Use `rustup` instead.

### Windows

```powershell
winget install --exact --id Git.Git
winget install --exact --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install --exact --id Rustlang.Rustup
```

Clone the project and build. On Linux and macOS:

> [!NOTE]
> If you do not require cross compilation, remove the `DYLD_LIBRARY_PATH="..."` part of all commands in this README.

```sh
git clone https://github.com/fulldecent/zellij-compact-bar-ng.git
cd zellij-compact-bar-ng
rustup show
cargo_bin=$(rustup which cargo)
export PATH="$(dirname "$cargo_bin"):$PATH"
export DYLD_LIBRARY_PATH="$(cd "$(dirname "$cargo_bin")/../lib" && pwd)" # macOS only; omit on Linux
cargo check --locked
cargo build --locked
```

In PowerShell:

```powershell
git clone https://github.com/fulldecent/zellij-compact-bar-ng.git
Set-Location zellij-compact-bar-ng
rustup show
$cargo = rustup which cargo
if (-not $cargo) { exit 1 }
$bin = Split-Path $cargo
$env:PATH = "$bin;$env:PATH"
cargo check --locked
cargo build --locked
```

Run this directly with:

```sh
zellij --layout layout/dev.kdl
```

### Testing

```sh
rustup show
cargo_bin=$(rustup which cargo)
export PATH="$(dirname "$cargo_bin"):$PATH"
export DYLD_LIBRARY_PATH="$(cd "$(dirname "$cargo_bin")/../lib" && pwd)" # macOS only; omit on Linux
cargo test --locked --target "$(rustc -vV | sed -n 's/^host: //p')"
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

`cargo test` runs the Rust tests in `src/` and `tests/widths.rs`. The target in [.cargo/config.toml](.cargo/config.toml) is `wasm32-wasip1`, and that wasm cannot run these tests. [tests/snapshot.sh](tests/snapshot.sh) builds the release wasm, runs every script in [shots/](shots/), and exits non-zero unless those bytes match the committed `shots/*.ansi.txt` files. SVG is traced. `diff` does not compare it. The picture is committed as [screenshot.svg](screenshot.svg) at the repository root.

The host is [Zellij Plugin Snapshot](https://github.com/fulldecent/zellij-plugin-snapshot) 0.2.2. Install that published crate once. `cargo install` compiles it and puts `zellij-plugin-snapshot` on `PATH`. `[dependencies]` and `[dev-dependencies]` link a library into the plugin wasm or into `cargo test`. This host is a command, so those fields leave it uninstalled.

```sh
rustup show
cargo_bin=$(rustup which cargo)
export PATH="$(dirname "$cargo_bin"):$PATH"
export DYLD_LIBRARY_PATH="$(cd "$(dirname "$cargo_bin")/../lib" && pwd)" # macOS only; omit on Linux
cargo install zellij-plugin-snapshot --version 0.2.2 --locked
sh tests/snapshot.sh
```

```sh
npx prettier@latest --check . --write
npx markdownlint-cli@latest "**/*.md" --fix
```

### Releases

Use `fix:`, `feat:` or `BREAKING CHANGE:` in your commit messages. When you push commits to `main`, the release workflow will create a pull request which bumps the version and kicks off a release when you merge.

The [release workflow](.github/workflows/release.yml) uses Release Please's `rust` release type. That pull request bumps the version in [Cargo.toml](Cargo.toml) and [Cargo.lock](Cargo.lock). The package name is `plugin`. `include-component-in-tag: false` keeps the tag `vMAJOR.MINOR.PATCH`. A tag shaped `plugin-v1.2.3` does not pass the publish step.

The released binary is named `com.github.fulldecent.zellij-compact-bar-ng.wasm`.

### Maintenance

The project administrator completes these maintenance tasks each month.

1. Identify external Actions in [.github/workflows](./.github/workflows) and update them when it is safe.
1. Review the Rust toolchain in `rust-toolchain.toml`.
1. Review [zellij-plugin-snapshot](https://github.com/fulldecent/zellij-plugin-snapshot) releases. Update every `cargo install zellij-plugin-snapshot --version` line. Regenerate each `shots/*.ansi.txt` and its SVG when the host output changes. Commit [screenshot.svg](screenshot.svg) at the repository root. Commit the other SVG files beside their YAML scripts.

## Project scope

This compact bar is intended to replace the built-in Zellij compact bar ([`default-plugins/compact-bar` at v0.45.1](https://github.com/zellij-org/zellij/tree/v0.45.1/default-plugins/compact-bar)). In this interest, we limit this project only to the following features which we consider to be the highest priority.

* One row: Zellij, the session name, and the mode, then ribbon tabs, then the key hints
* The mode word uses the compact-bar text, spacing, and emphasis colors. The hint block does not repeat it
* Ribbon tabs that keep their names while the hints can still shorten
* Key hints that take only the columns they need, and give those columns back before a tab name is shortened
* Theme colors from the active Zellij session

Out of scope:

* No `Ctrl +` label and no Alt group on the hint block
* No swap-layout indicator, tooltip, or nested-session hint from the built-in compact bar
* No separate color scheme file
* No format-string language or extra widgets
* Layouts do not point at an HTTPS plugin URL

## References

1. We use "Title Case" only for proper nouns, this includes the name of our project.
1. We use a workaround so that rustup works without replacing your system Rust programs ([issue](https://github.com/rust-lang/rustup/issues/5025#issuecomment-6869331794)).
1. This project is built based on [best practices documented in zellij-plugin-template](https://github.com/fulldecent/zellij-plugin-template), release v0.5.0.
1. This project is built based on [best practices documented in rust-template](https://github.com/fulldecent/rust-template/), release v1.0.0.
1. This project is built based on [best practices documented in project-template](https://github.com/fulldecent/project-template), release v1.3.0.
1. Zellij offers another installation method that points your layout configuration to an HTTPS URL. We consider that feature wrong and deprecated.
1. We speak of the official rustup installation recommendation as ugly. [Reported upstream](https://github.com/rust-lang/rust/issues/163468).
1. Render snapshots follow [Zellij Plugin Snapshot](https://github.com/fulldecent/zellij-plugin-snapshot) 0.2.2. [tests/snapshot.sh](tests/snapshot.sh) compares every `shots/*.yaml` against `shots/{name}.ansi.txt`. [screenshot.svg](screenshot.svg) is the picture in this README.
1. The mode word follows [Zellij’s `default-plugins/compact-bar` `create_mode_part`](https://github.com/zellij-org/zellij/blob/v0.45.1/default-plugins/compact-bar/src/line.rs) at tag `v0.45.1` (MIT): a space, `Debug` of the mode in uppercase, and a space. Normal uses `text_unselected.emphasis_2`, locked uses `emphasis_3`, and every other mode uses `emphasis_0`. The word is bold on `text_unselected.background`. The `Zellij` word and the session name use the same padding and weight as that file’s `Zellij` and `(session)` parts. Scroll's Debug name is `Scroll`, so the word is `SCROLL`. Session's is `SESSION`. The hint block does not repeat that word.
1. The ribbon tabs follow [zellij-tab-bar-ng](https://github.com/fulldecent/zellij-tab-bar-ng). That fitting rule follows [Zellij’s `default-plugins/tab-bar`](https://github.com/zellij-org/zellij/tree/v0.45.1/default-plugins/tab-bar) at tag `v0.45.1` (MIT): keep the active tab, add neighbors toward the shorter side, and collapse the rest to `← +N` / `+N →`. This row draws the ribbons only. The session placard stays in the compact-bar prefix.
1. The key hints follow [zellij-status-bar-ng](https://github.com/fulldecent/zellij-status-bar-ng), which follows [Zellij’s `default-plugins/status-bar`](https://github.com/zellij-org/zellij/tree/v0.45.1/default-plugins/status-bar) at tag `v0.45.1` (MIT). This row leaves out the `Ctrl +` label and the Alt group, and it does not pad the hint block out to the edge of the screen.
1. Release Please's [`rust` release type](https://github.com/googleapis/release-please/blob/main/docs/customizing.md) bumps [Cargo.toml](Cargo.toml) and [Cargo.lock](Cargo.lock). [`include-component-in-tag: false`](https://github.com/googleapis/release-please/blob/main/docs/manifest-releaser.md) keeps the GitHub tag `vMAJOR.MINOR.PATCH`.
1. The Rust ignore rules in [.gitignore](.gitignore) come from [GitHub's Rust gitignore](https://github.com/github/gitignore/blob/main/Rust.gitignore).
1. This project is released under the [MIT license](./LICENSE.md).
