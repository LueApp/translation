# AI Translate

A native, lightweight translation tool for Ubuntu/KDE — translate the **selection**,
a **screen region (OCR)**, or **typed text**, via a global hotkey, with a free
default engine and optional AI-model backends for much better quality.

Built in Rust (egui GUI — no webkit), tested on **Ubuntu 26.04 / KDE Plasma 6 (Wayland)**.

## Triggers

| Action | Hotkey | What it does |
|---|---|---|
| Translate selection | **Meta+S** | Reads PRIMARY selection when available, otherwise the clipboard; translates it, shows the result **at the mouse cursor**, and **copies it to the clipboard** |
| Translate clipboard | **Meta+Shift+S** | Reads text already copied to the regular clipboard, translates it, shows the result at the cursor, and copies the translation |
| Capture & OCR | **Ctrl+Alt+R** | Drag a screen region → Tesseract OCR → translate → result window at cursor + clipboard |
| Popup | **Meta+Shift+T** | Opens a type/paste window at the cursor |

Some input fields, including Codex and WeChat fields, do not publish their
highlighted text as PRIMARY. The shortcut may then use older clipboard text.
Press **Ctrl+C** first if you need the exact text from one of those fields.
Then press **Meta+Shift+S** to translate that copied text directly.

**Window placement on Wayland:** a background daemon's window can't self-position
or auto-raise on Wayland. Two KDE mechanisms make it work: a **KWin window rule**
(`wmclass=ai-translate` → keep-above + no focus-stealing) so it surfaces on top,
and a tiny **KWin script** (driven over D-Bus on open) that moves the window to
`workspace.cursorPos`, clamped to the cursor's monitor. The translation is also
always copied to the clipboard as a fallback.

The window rule lives in `~/.config/kwinrulesrc` (added automatically). If you
ever want the window elsewhere, change/remove that rule in System Settings →
Window Management → Window Rules ("AI Translate at cursor").

Hotkeys are registered with KDE's KGlobalAccel and can be changed in
**System Settings → Shortcuts** (component "AI Translate"). They were chosen to
avoid clashing with existing shortcuts (e.g. Crow Translate).

You can also launch from the app menu ("AI Translate"), and right-click the menu
entry for "Translate Selection" / "Capture & Translate (OCR)".

## Translation backends

Configured in `~/.config/ai-translate/config.toml` (`provider = …`):

- `mymemory` — **default**, free, no API key. Decent, but literal at times.
- `ai` — **OpenAI-compatible** chat API (your key). Best quality. Works with
  domestic LLMs reachable in CN: DeepSeek, Moonshot/Kimi, Zhipu/GLM, Qwen
  (DashScope compatible-mode), Doubao/Volcano — and OpenAI itself.
- `libre` — LibreTranslate. Defaults to the free, keyless mirror
  `https://translate.disroot.org` (point `libre_url` at your own instance if you
  self-host; `libretranslate.com` itself now requires an API key).
- `google` — free Google endpoint. **Blocked behind the GFW** — only works if you
  set `proxy_url` (see below) to route through a VPN/proxy.

### Ordered fallback sources

Add sources in the popup's **⚙ Settings** panel (scroll to **Translation
sequence**), or edit `config.toml` directly.
Sources are tried in list order. A failed or timed-out source moves to the next;
the popup shows the successful source label, and `ai-translate text` writes it to
stderr while keeping stdout as translation text. The timeout is in seconds for
the whole source attempt, including all chunks of long text.

```toml
[[sources]]
provider = "ai"
label = "DeepSeek primary"
timeout_secs = 12
proxy_url = "direct"  # bypass a proxy that cannot reach this endpoint
ai_base_url = "https://api.deepseek.com/v1"
ai_model = "deepseek-chat"
ai_key = "sk-..."

[[sources]]
provider = "ai"
label = "Backup model"
timeout_secs = 8
ai_base_url = "https://example.com/v1"
ai_model = "backup-model"
ai_key = "sk-..."

[[sources]]
provider = "mymemory"
label = "Free fallback"
timeout_secs = 10
```

Each AI or LibreTranslate entry may have its own URL, model, and key. Blank fields
inherit the existing single-provider settings. When `sources` is absent or empty,
the old `provider` setting works as before. Set `timeout_secs` above zero.
Each source can also set `proxy_url`: blank inherits the global proxy, `direct`
disables proxies, and a URL uses that proxy for this source.

### Proxy (for blocked endpoints)

To reach providers blocked on your network (e.g. Google), set a proxy that all
backends route through. Three ways, in precedence order:

1. **In-app** — click the **⚙** button in the popup, fill in **Proxy URL**, and
   press **Save** (writes `config.toml`). Same panel also sets your AI key,
   AI endpoint/model, and LibreTranslate URL — no file editing needed.
2. **Config file** — set `proxy_url` in `~/.config/ai-translate/config.toml`:
   ```toml
   proxy_url = "http://127.0.0.1:7890"     # or socks5://127.0.0.1:7891
   ```
3. **Environment** — if `proxy_url` is empty, `HTTP_PROXY` / `HTTPS_PROXY` /
   `ALL_PROXY` (and `NO_PROXY`) are honored automatically. Note: the hotkey
   daemon (a systemd user service) won't see vars you only `export` in a shell,
   so prefer #1 or #2 for the global-hotkey triggers.

Set `proxy_url = "direct"` to bypass all proxies. Leave it empty (`""`) to
use proxy settings from the environment.

### Settings panel

The **⚙** button in the popup opens an in-app editor for everything that isn't a
per-translation choice — proxy, AI key/endpoint/model, LibreTranslate URL/key.
Edits apply to the current session immediately; **Save** persists them to
`~/.config/ai-translate/config.toml` for future launches.

Use **Import settings…** / **Export settings…** at the top of Settings to open
a native file chooser and restore or back up a TOML configuration. Export includes
the current session's settings, ordered translation sources, and API keys. Import
replaces the current session's settings only after the file parses successfully;
click **Save** to keep them for future launches. Existing `config.toml` files can
also be imported. Cancelling the chooser leaves settings unchanged.

### Enable AI (recommended)

Edit `~/.config/ai-translate/config.toml`:

```toml
provider = "ai"
ai_base_url = "https://api.deepseek.com/v1"   # or your provider's base
ai_model    = "deepseek-chat"                  # provider's model id
ai_key      = "sk-..."                          # your key
```

Common presets (base_url / model):

| Provider | ai_base_url | ai_model |
|---|---|---|
| DeepSeek | `https://api.deepseek.com/v1` | `deepseek-chat` |
| Moonshot (Kimi) | `https://api.moonshot.cn/v1` | `moonshot-v1-8k` |
| Zhipu (GLM) | `https://open.bigmodel.cn/api/paas/v4` | `glm-4-flash` |
| Qwen (DashScope) | `https://dashscope.aliyuncs.com/compatible-mode/v1` | `qwen-plus` |
| OpenAI | `https://api.openai.com/v1` | `gpt-4o-mini` |

`source_lang = "auto"` auto-detects; if the text is already in `target_lang`
it flips to English (so selection-translate always does something useful).
With the AI backend, entering or selecting a single word automatically produces
a concise dictionary-style entry containing its pronunciation and commonly used
meanings, grouped by part of speech and ordered by frequency. Longer text is
translated normally.

## OCR languages

Tesseract is used for OCR. Only `eng` is installed by default. For more:

```bash
sudo apt install tesseract-ocr-chi-sim tesseract-ocr-jpn   # etc.
```

then set `ocr_langs = "eng+chi_sim"` in the config.

## Commands

```bash
ai-translate                 # popup (default)
ai-translate selection       # translate current selection
ai-translate clipboard       # translate text already copied to clipboard
ai-translate ocr             # capture region, OCR, translate
ai-translate text "hello"    # translate to stdout (no GUI)
ai-translate daemon          # the hotkey daemon (run by systemd)
ai-translate config-path     # print config file path
```

Use `ai-translate clipboard` after copying text from an input field that does
not expose PRIMARY selection. It opens the same translation popup and copies
the translation to the clipboard. The selection command and Meta+S keep their
existing behavior.

## Service

The hotkey daemon runs as a systemd user service:

```bash
systemctl --user status app-io.github.lue.AiTranslate.service
systemctl --user restart app-io.github.lue.AiTranslate.service
```

## Build & install from source

The latest prebuilt installer is
[`ai-translate-0.1.3-x86_64-linux.tar.gz`](site/downloads/ai-translate-0.1.3-x86_64-linux.tar.gz).
Verify its [SHA-256 checksum](site/downloads/ai-translate-0.1.3-x86_64-linux.tar.gz.sha256),
extract the archive, and run `./install.sh` from the extracted folder. Re-running
the installer upgrades the binary and restarts the global-hotkey daemon.

```bash
cargo build --release
install -m755 target/release/ai-translate ~/.local/bin/ai-translate
systemctl --user restart app-io.github.lue.AiTranslate.service
```

See `DESIGN.md` for the full cross-desktop architecture (X11/Wayland, GNOME vs
KDE, Flatpak packaging) this MVP is a first slice of.
