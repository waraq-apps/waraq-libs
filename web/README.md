# Shared web pieces

For the pages that run inside the C# shells (PDF, Hub, Mail, Sheets, Meet) and any program that shows HTML.

- `waraq-account.js`: the account button and panel. The shell injects it before the page exists; the script waits for
  DOMContentLoaded by itself, so it is safe in every shell. Plex font; name and e-mail cut off with an ellipsis; the avatar sits at
  z-index 40 (below the dimming of any dialog; `window.waraqAccount = { z: n }` or the CSS variable `--waraq-account-z` moves it).
- `waraq-update.js`: the update control (grey idle, a true spinner while checking, blue with a corner count when updates are ready).
  `WaraqUpdate.mount(container, { lang, state, count, onClick })`, then `.set({ state, count })`.
