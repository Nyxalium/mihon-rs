# mihon-rs Installation / Kurulum (English)

## Windows x64

1. Download `mihon-rs-windows-x64-<version>.zip` from GitHub Releases.
2. Extract the **whole** archive to a folder (`mihon-rs.exe`, `run.cmd`, `bridge/`, `library/` together).
3. Run `run.cmd`. If SmartScreen warns, choose **More info → Run anyway** (unsigned build).
4. No Java or Rust is required; the release bundles the runtime. Edge/Chrome/Brave is needed only for
   Cloudflare/Turnstile-protected sources (opened hidden off-screen when needed).

## Linux x64

Requirements: a desktop Linux x64 distribution with OpenGL/X11 or Wayland (Ubuntu 22.04+ / Debian 12+
recommended). No Java or Rust is required; the release bundles the JRE and Java bridge.

1. Download `mihon-rs-linux-x64-<version>.tar.gz` from GitHub Releases.
2. Extract and run:
   ```bash
   tar -xzf mihon-rs-linux-x64-<version>.tar.gz
   cd mihon-rs-linux-x64
   chmod +x run.sh mihon-rs bridge/jre/bin/java
   ./run.sh
   ```
   If your archive manager preserves permissions, `chmod` is not needed.
3. On Ubuntu/Debian, if OpenGL/X11 libraries are missing:
   ```bash
   sudo apt-get install -y libgl1 libegl1 libxkbcommon0 libxkbcommon-x11-0 libx11-6 libxcursor1 libxi6 libxrandr2
   ```
4. For Cloudflare/Turnstile-protected sources, install Google Chrome, Chromium, Microsoft Edge or Brave
   (`google-chrome`, `chromium`, `chromium-browser`, `microsoft-edge` or `brave-browser` on `PATH` or
   `/usr/bin`). The app launches it hidden/offscreen only when solving a challenge.
5. First start is empty: open **Browse → Extensions** (top-right icon), add a repository URL such as
   `https://raw.githubusercontent.com/keiyoushi/extensions/repo/index.json`, then install extensions.

User data on Linux is stored in `~/.local/share/mihon-rs` or `$XDG_DATA_HOME/mihon-rs`
(`%LOCALAPPDATA%\mihon-rs` on Windows).

## Adding extensions (all platforms)

1. Open **Browse** and click the extension manager icon (**Extensions**).
2. Enter a repository URL (example Keiyoushi URL above) and click **Add repository**.
3. Install extensions from the catalog. No third-party extensions are bundled with the app.

## Local library

Put manga folders / CBZ files in the bundled `library/` folder, or pass a folder:

```bash
./mihon-rs "/path/to/manga"     # Linux
mihon-rs.exe "D:\Manga"        # Windows
```

## License

Project code: Apache-2.0 (`LICENSE`). Third-party notices: `THIRD_PARTY_NOTICES.md`.
