# Waraq Flags

`waraq-flags` lets a feature ship in every Waraq app and the Waraq Hub while it stays off
until a person turns it on. Every flag is off by default.

- **One file for the suite:** `Waraq/flags.toml` in the per-user local configuration folder
  (`%LOCALAPPDATA%` on Windows, `~/Library/Application Support` on macOS, `$XDG_CONFIG_HOME` on
  Linux), beside the AI layer's `Waraq/ai`. `WARAQ_FLAGS_FILE` names another file.
- **One run:** `WARAQ_FLAGS=AI-MCP,-AI-MODELS` overrides the file.
- **Never crashes:** a missing or damaged file means every flag is at its default, with the
  reason in `Flags::problems`. `set` changes one flag atomically and keeps everything else in the
  file; it refuses to touch a file it cannot read.
- **Browser:** no file, no environment: every flag is at its default.

## Flags

| Constant | Id | What it gates |
|---|---|---|
| `AI_MCP` | `AI-MCP` | AI agents using the Waraq apps through MCP: the launcher's AI agents settings, the `waraq-ai-mcp` gateway, the apps' agent connection settings |
| `AI_MODELS` | `AI-MODELS` | Choosing AI models and services for AI tools such as Generative Fill |

A new flag is a new constant here and a row in `ALL`, so the launcher can list it and every app
names it the same way.

## Use

```rust
let flags = waraq_flags::load();
if flags.enabled(&waraq_flags::AI_MCP) {
    // show the agent connection settings
}
```

The launcher turns a flag on with `waraq_flags::set(&path, waraq_flags::AI_MCP.id, true)`, where
`path` is `waraq_flags::default_path()`. Apps read the flags when they start; a flag changed
while an app runs takes effect at its next start, unless the app loads them again.
