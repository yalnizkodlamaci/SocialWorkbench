# Social Workbench

[Türkçe](README.tr.md)

A Windows desktop app that opens your social media sites in one window and keeps a notebook of what you posted and how it did. An AI assistant can read the notebook and suggest what to try next.

[**Download for Windows**](https://github.com/yalnizkodlamaci/SocialWorkbench/releases/latest/download/SocialWorkbench-Setup.exe) · [Website](https://yalnizkodlamaci.com/social-workbench.html)

![The notebook with sample posts](docs/ekran.webp)

> **The interface is in Turkish**, and so are most names in the code. The MCP tools are described in English.

The installer is not code signed, so Windows SmartScreen may warn you the first time.

**Want to help?** [Here is where to start](#help-build-it).

## What it does

- **Sites:** YouTube, X, Instagram, TikTok, LinkedIn, Reddit, Facebook and Telegram open inside the app as they are. You sign in once and the session stays on your computer.
- **Notebook:** when you visit your own profile, the posts and numbers you see are written down. Each post is compared with your own median, so you see what did well for you. Each account shows how old its numbers are, and **Tüm Profilleri Yenile** (refresh all profiles) reads your own profile pages again.
- **Notes and trials:** add topic, opening, music and the original file. Write down one thing to try, then whether it worked. What you learn stays as a rule.
- **Music:** while your own Reel plays, it measures where the music peaks and whether the picture changes at the same moment. No audio or video is saved.
- **Queue:** plan a post and its first comment. When the time comes, the app reminds you, copies the plain text and opens the site. It warns you about two Instagram posts within 24 hours and about LinkedIn at night. You press publish.
- **Obsidian:** the notebook is also written as Markdown to `Documents\Sosyal Medya Defteri`.

**It is not a bot.** The app does not like, follow, reply or post by itself. It opens pages only to read your own profiles, when you ask for a refresh or when an AI assistant you allowed asks for one. What is being read is shown at the bottom of the window, with a stop button.

## With AI assistants

`social-workbench.exe mcp` starts a local MCP server over stdio. The app shows the settings to copy into Claude, Cursor or similar tools.

The assistant can read the notebook, look at files you linked to a post, write its assessment, keep trials and rules, and plan posts in the queue.

While the app is open it can also read live. You choose how far that goes on the **Yapay Zekâ** (AI) screen:

| Permission | What the assistant can do |
|---|---|
| Yalnız Defter (notebook only) | Read the last saved notebook |
| Canlı Okuma + Canlı Gezinti (default) | Refresh your profiles, read posts/comments/analytics/Reddit inbox, and **browse live signed-in tabs** (navigate, scroll, read page/feed text, take real WebView2 JPEG screenshots, read-only navigation clicks) |
| Canlı Gezinti + Taslak Hazırlama (with drafts) | Also open the site's compose screen with the text filled in. You approve it and press the site's share button |

Live browsing tools: `live_navigate`, `live_scroll`, `live_read_page`, `live_screenshot`, `live_click`. Live data & draft tools: `live_status`, `live_refresh`, `live_read`, `live_draft`. Queue tools: `list_queue`, `upsert_queue`, `set_queue_status`, `delete_queue`.

The assistant's process talks to the app over `127.0.0.1` only, with a random key that is new at every start and gone when the app closes. The assistant cannot see passwords, cookies, security settings or private messages (`/direct`, `/messages`, `/messaging`), and no tool can publish, like, follow, delete or reply. Durable strategy and rules can live directly in your Obsidian vault (`Documents\Sosyal Medya Defteri`).

## Build it yourself

You need Windows 10 or 11, a current stable [Rust](https://rustup.rs) with the MSVC build tools, and the WebView2 runtime, which Windows 11 already has. Node is only needed for the helper scripts.

```
git clone https://github.com/yalnizkodlamaci/SocialWorkbench
cd SocialWorkbench
cargo test
cargo build --release
```

The program is then at `target\release\social-workbench.exe`.

The tests use a temporary folder. Set `SOCIAL_WORKBENCH_DENEME` to an empty folder and the app leaves your real notebook alone too.

| File | Contents |
|---|---|
| `cekirdek/canli_web.js`, `cekirdek/okuma.js` | Read your own profile, posts, comments and statistics. If a site changes its layout, these are the files to fix |
| `cekirdek/okuyucu.rs`, `cekirdek/gezgin.rs` | Opens pages for refresh and powers live WebView browsing + native WebView2 JPEG screenshots |
| `cekirdek/kopru.rs`, `cekirdek/taslak.rs` | Local bridge to the assistant, and drafts waiting for your approval |
| `cekirdek/kasa.rs`, `cekirdek/defter.rs` | The notebook and its Markdown copy |
| `cekirdek/analiz.rs` | Comparison with your own median |
| `cekirdek/muzik.js` | Music measurement |
| `cekirdek/mcp.rs` | Tools for AI assistants |
| `moduller/<name>/modul.js` | One screen each |

## Help build it

One person brought it this far, and there is plenty left to do. You don't have to write code: install it, try it, and [open an issue](https://github.com/yalnizkodlamaci/SocialWorkbench/issues) when something breaks.

Good places to start:

- **Fix a site.** When a site changes its layout, its numbers stop being read. The readers are `cekirdek/canli_web.js` and `cekirdek/okuma.js`.
- **Tell which site stopped working.** Write the site and the page you were on.
- **Translate the interface to English.** The texts are in `moduller/*/modul.js` and `arayuz/`.

Fork the repository, make your change, check that `cargo test` passes and send a pull request. For something big, open an issue first so nobody does the same work twice.

## Privacy

- Your notebook and sessions stay on your computer, in `%APPDATA%\com.yalnizkodlamaci.socialworkbench`. No usage data or error reports are sent.
- Passwords and cookie values are not read.
- Only the pages you open and your own profiles, posts and statistics are read. For Telegram, only the public web pages of the channels you add are read, without signing in.
- Sites may not want their pages read by a program, and refreshing very often can put an account at risk. An assistant cannot refresh the same profile within three minutes or open more than 60 pages an hour.
- The installed app reads the latest release from this repository when it starts.

## License

[GPL-3.0-or-later](LICENSE), © 2026 Metehan Öztürk

Not affiliated with any of the sites it opens.
