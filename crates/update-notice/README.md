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
- **Hub installed** (`%LOCALAPPDATA%\Programs\Waraq\Hub\Waraq Hub.exe` exists): the site is not asked. Like
  Office/Adobe, the bar shows only once the Hub has **staged** a newer version
  (`Programs\Waraq\Staged\<id>\stage.json`, its `version` newer than `Apps\<id>\waraq-package.json`):
  «التحديث جاهز — أعد تشغيل البرنامج لتثبيته» · **«أعد التشغيل الآن»** · «لاحقاً». While the program is open the bar looks
  for a newly staged update every 5 minutes. The person is never sent to the Hub or to the site.
  The button gives `BarAction::Restart`, and the **program** then:
  1. saves its open work (its own save flow; if the person cancels, stop: the bar stays);
  2. calls `waraq_update_notice::hand_to_hub(bar.config())`: `Waraq Hub.exe --background --restart <id>`, not waited on;
  3. if that returned `true`, exits at once (no "save changes?" prompt: the work is saved). The Hub (0.1.28+) waits
     for the exe in `Apps\<id>` to exit, verifies and installs the staged update and opens the program again.
     An older Hub ignores `--restart`: it installs once the program is closed but does not reopen it.
- **At start**, before the window is made: `if waraq_update_notice::restart_into_staged_update(&cfg) { return; }`.
  With the Hub and a staged newer version it hands off the same way and the program exits; the Hub opens the
  new version in about 5 s. The same version is handed off at most once per 30 minutes, so a failed install
  (the Hub reopens the old version) never loops.
- **No Hub:** the site is asked once a day: «يتوفر إصدار جديد X» · **«حدّث الآن»** · «لاحقاً»; «حدّث الآن» opens
  `https://waraqapps.com/hub` (`download_page`).
- «لاحقاً» hides the bar until a later version.
- **Help ▸ Check for Updates with the Hub** (Hub 0.1.29+): call `bar.check_now(ctx)`. It returns `true` and runs
  `Waraq Hub.exe --background --check <id>` in the background. The Hub asks the site now and stages a newer version.
  The bar shows «جارٍ البحث عن تحديث…», then the «التحديث جاهز» bar (a newer `stage.json`) or «لديك أحدث نسخة» with
  «حسناً» (`Staged\<id>\check.json`, result `current`/`installed`). «تعذّر البحث عن تحديث الآن» covers an error or
  3 minutes without an answer. A Hub older than 0.1.29 gives «حدّث مركز ورق ليبحث عن التحديثات». Without the Hub,
  `check_now` returns `false` and the app runs its own check (`Updater` + `ask_now`) as before.
  A program drawing the bar itself reads `bar.status()` and `status_words(lang, &status)`, and sends
  `bar.act(BarAction::Dismiss)` for «حسناً».

```rust
// main, before the window:
let cfg = waraq_update_notice::Config::new("sheets", env!("CARGO_PKG_VERSION"));
if waraq_update_notice::restart_into_staged_update(&cfg) { return Ok(()); }

// every frame:
if bar.show(ui, lang) == BarAction::Restart {
    if app.save_all_open_work() && waraq_update_notice::hand_to_hub(bar.config()) {
        bar.hide();
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
    }
}
```

A program that draws the bar with its own widgets uses `bar.words(lang, &notice)` for the words,
`bar.primary_action()` for the first button, and `bar.act(..)` for UpdateNow / Later.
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
  `open_update(cfg, &url)` first, which opens `waraq://hub` (or `<site>/hub` without the Hub). With the Hub, prefer the bar's restart.

One source (waraqapps.com with the Hub's identity), one installer (the Hub), no GitHub calls and no rate limit.
