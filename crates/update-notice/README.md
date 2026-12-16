# waraq-update-notice

The in-app notice that a newer version of a Waraq program is on waraqapps.com. The program only tells the
person; the **Waraq Hub installs** the update (while the program is closed).

## Use in an egui program (one call at start-up, one per frame)

```rust
use waraq_update_notice::{Config, ui::{Lang, UpdateBar}};

// when the window is made (never blocks: the check runs on its own thread)
let bar = UpdateBar::start(Config::new("write", env!("CARGO_PKG_VERSION")), &ctx);
// every frame, before the central panel
bar.show(ui, if arabic { Lang::Ar } else { Lang::En });
```

Product ids are the site's: `write`, `sheets`, `slides`, `pdf`, …

## What it does

- At most once a day it asks `GET <site>/api/update?product=<id>&platform=windows&version=<current>`
  (the Hub's question). Between checks the last answer is kept in `%APPDATA%\Waraq\update-notice-<id>.json`.
- The current version is `version` in `waraq-package.json` beside the exe when there is one (the file in every
  published zip, which the Hub reads too), else the version the program passes.
- Signed in: the account token goes in `Authorization`, chosen like the Hub's `HubAccount.AuthToken`
  (the owner token when `account.json` marks the owner, else the newest token in `account.json` and the
  `licence-<id>.json` files). So the owner sees updates of owner-only products and licensed users see theirs.
  The token is passed through only: never logged, shown or written. Signed out (no `account.json`): no header.
- Newer version: a thin bar at the top of the window, Waraq tokens (`info_bg`, kit buttons):
  «يتوفر إصدار جديد X» · **«حدّث الآن»** · «لاحقاً» (English: "A new version X is available" · Update now · Later).
  - «حدّث الآن» opens `waraq://hub`; the Hub shows the update and installs it when the program closes.
    Without the Hub, the site opens instead.
  - «لاحقاً» hides the bar until a later version.
- The check runs on its own thread, only after the window drew its first frame (+1.5 s). Offline, a timeout (5 s), an HTTP error, a bad answer or `update: null`: nothing is shown, nothing fails.
- Base: `WARAQ_API_BASE`, or `base` in `%APPDATA%\Waraq\config.json`, else `https://waraqapps.com`
  (https only, or a test server on 127.0.0.1/localhost).

## PDFWaraq, for the same look

PDFWaraq gets the update with its daily licence check (`/api/licence` returns `update`). Its page shows the
notice inside the window (route `updatestate`), and its update button (route `updatenow`) asks the Hub
(`Waraq Hub.exe --update pdf`), or updates itself when there is no Hub; the swap happens at the next start.
The Rust programs use this bar instead: same words, inside the window, no native dialog, the Hub installs.

## Tests

`cargo test -p waraq-update-notice`: version order, the token choice, a mock site on 127.0.0.1 (update,
`null`, owner-only, offline, timeout, bad answer, once a day, «لاحقاً») and the bar's buttons.
Pictures: `cargo test -p waraq-update-notice --test pictures -- --ignored` with `WARAQ_SNAPSHOT_DIR`.

## With `waraq_update::updater::Updater` (WriteWaraq, SheetsWaraq, SlidesWaraq)

These apps already have the suite's `Updater` (Help ▸ Check for Updates, the self-update worker). It used to ask
GitHub. Now:

- **Start-up:** the app does not call `Updater::check_at_start`; the `UpdateBar` checks in the background
  (once a day) and shows the bar.
- **Help ▸ Check for Updates:** the `Updater` keeps its dialog, but its source is the site:
  `Updater::with_source(..)` with a closure that calls `waraq_update_notice::ask_now(bar.config())` and turns
  the `SiteUpdate` into a `Release` (tag `v<version>`, `html_url = update_page(cfg)`, no assets: the program
  never downloads the site's files itself; the Hub installs them).
- **Download / Update now in that dialog** gives `Action::OpenUrl(update_page)`: the app passes the URL to
  `open_update(cfg, &url)` first, which opens `waraq://hub` (or the site without the Hub).

One source (waraqapps.com with the Hub's identity), one installer (the Hub), no GitHub calls and no rate limit.
