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
- **Notebook:** when you visit your own profile, the posts and numbers you see are written down. Each post is compared with your own median, so you see what did well for you.
- **Notes and trials:** add topic, opening, music and the original file. Write down one thing to try, then whether it worked. What you learn stays as a rule.
- **Music:** while your own Reel plays, it measures where the music peaks and whether the picture changes at the same moment. No audio or video is saved.
- **Queue:** plan a post. When the time comes, the app reminds you, copies the text and opens the site. You press publish.
- **Obsidian:** the notebook is also written as Markdown to `Documents\Sosyal Medya Defteri`.

**It is not a bot.** The app does not browse, click, like, reply or post by itself.

The queue, the per post report card and the music measurement are newer than the 2.1.0 installer. Build from source to try them.

## With AI assistants

`social-workbench.exe mcp` starts a local MCP server over stdio. The app shows the settings to copy into Claude, Cursor or similar tools.

The assistant can read the notebook, look at files you linked to a post, write its assessment, and keep trials and rules. It cannot see passwords, cookies or non-public videos, and it cannot post.

## Build it yourself

You need Windows 10 or 11, a current stable [Rust](https://rustup.rs) with the MSVC build tools, and the WebView2 runtime, which Windows 11 already has. Node is only needed for the helper scripts.

```
git clone https://github.com/yalnizkodlamaci/SocialWorkbench
cd SocialWorkbench
cargo test
cargo build --release
```

The program is then at `target\release\social-workbench.exe`.

Set `SOCIAL_WORKBENCH_DENEME` to an empty folder and the app and its tests leave your real notebook alone.

| File | Contents |
|---|---|
| `cekirdek/canli_web.js` | Reads your own profile page. If a site changes its layout, this is the file to fix |
| `cekirdek/kasa.rs`, `cekirdek/defter.rs` | The notebook and its Markdown copy |
| `cekirdek/analiz.rs` | Comparison with your own median |
| `cekirdek/muzik.js` | Music measurement |
| `cekirdek/mcp.rs` | Tools for AI assistants |
| `moduller/<name>/modul.js` | One screen each |

## Help build it

One person brought it this far, and there is plenty left to do. You don't have to write code: install it, try it, and [open an issue](https://github.com/yalnizkodlamaci/SocialWorkbench/issues) when something breaks.

Good places to start:

- **Fix a site.** When a site changes its layout, its numbers stop being read. The reader is `cekirdek/canli_web.js`.
- **Tell which site stopped working.** Write the site and the page you were on.
- **Translate the interface to English.** The texts are in `moduller/*/modul.js` and `arayuz/`.

Fork the repository, make your change, check that `cargo test` passes and send a pull request. For something big, open an issue first so nobody does the same work twice.

## Privacy

- Your notebook and sessions stay on your computer, in `%APPDATA%\com.yalnizkodlamaci.socialworkbench`. No usage data or error reports are sent.
- Passwords and cookie values are not read.
- Only the page you opened is read. The one exception is Telegram: the public web pages of the channels you add are read without signing in.
- The installed app reads the latest release from this repository when it starts.

## License

[GPL-3.0-or-later](LICENSE), © 2026 Metehan Öztürk

Not affiliated with any of the sites it opens.
