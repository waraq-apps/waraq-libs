# waraq

The waraq libraries in one dependency. An app pins one revision of this crate and turns on features; everything is imported as `waraq::<crate>`.

```toml
[workspace.dependencies]
waraq = { git = "https://github.com/waraq-apps/waraq-libs", rev = "…" }

# crates/ui-egui/Cargo.toml
waraq = { workspace = true, features = ["ui", "color-ui", "draw", "imaging", "keymap", "platform-appearance"] }
```

## Always on

`waraq::theme`, `waraq::i18n`, `waraq::host`.

## Features

- One feature per crate, named after the crate without `waraq-`: `color-ui` turns on `waraq-color-ui` and re-exports it as `waraq::color_ui`.
- `gpu-yuv` enables the GPU YUV provider through `waraq::gpu_yuv`.
- `ui` turns on `waraq-ui` (`waraq::ui`), re-exports `egui` (`waraq::egui`, the egui the library is built with) and forwards `ui` to every enabled crate.
- `screen-testing` implies `ui` and forwards to every enabled crate.
- Each crate feature is forwarded as `<crate>-<feature>` (`platform-appearance`, `text-hyphen`, `ui-window-frame`).
- A crate whose `ui` needs another family's `ui` turns that family's feature on (`draw` turns on `color-ui`).

The `[features]` table in `Cargo.toml` is written by `tests/features.rs` from the member crates' manifests. After changing a member's features or adding a crate, run `UPDATE_FACADE=1 cargo test -p waraq -- integration::features` and commit the result. A comment on a feature line marks a crate that does not build for `wasm32-unknown-unknown`.

Reached through other crates, not named in the facade: the six library crates (`waraq-ui-contract` to `waraq-ui-shell`), `waraq-ui-macros` and `waraq-behavior` through `waraq-ui`, and `waraq-win32` through `waraq-window`.

Not in the facade, because they are tools or test harnesses: `waraq-ui-gallery`, `story-render`, `feature-root` (the features local builds resolve with), `waraq-ui-bench`, `waraq-ui-test-kit`, `waraq-fonts-build` (a build-script helper), `waraq-design-lint`, `waraq-plate-test`, `waraq-media-testkit`, `waraq-render-parity`.

## Family dependencies

`tests/families.rs` fails when one family crate's `ui` depends on another family crate's `ui`. `waraq-color-ui` is the base family that any family may use.

## egui fork

`waraq::egui_fork::{GIT, REV}` name the egui fork the library is built with, and `check_lockfile(lock)` checks that an app's `Cargo.lock` takes every egui package from it. `WINIT_GIT` and `WINIT_REV` name the winit fork that this egui revision needs (its egui-winit calls `with_tool_window`), and `check_lockfile` also checks that winit comes from it. An app's xtask calls it in its `ci` and `check` commands. The app's workspace must also patch egui and winit to these forks, since `[patch]` applies only at the workspace root. An app that moves its egui pin without moving its winit pin fails to compile on Windows. For the same reason it patches skrifa to `vendor/skrifa` with `skrifa = { git = "https://github.com/waraq-apps/waraq-libs", rev = "<rev>" }` at its waraq-libs `rev`: epaint draws hinted text with skrifa 0.44, and without the entry the first draw of a tall narrow letter in a face without hinting instructions can fail to return.
