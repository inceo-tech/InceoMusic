<div align="center">

<img src="assets/icon/icon.png" alt="Inceo Music Logo" width="128" height="128" />

# Inceo Music (Windows)

**A fast, native YouTube Music & Offline Folder Music Player for Windows**

Developed by **Manish Khator**

[![Windows](https://img.shields.io/badge/Platform-Windows%2010%2F11%20(x64)-0078D6?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/inceo-tech/InceoMusic/releases/latest)
[![Release](https://img.shields.io/badge/Release-v0.5.3-FF2E63?style=for-the-badge)](https://github.com/inceo-tech/InceoMusic/releases/latest)
[![Telegram](https://img.shields.io/badge/Telegram-@inceo__tech-26A5E4?style=for-the-badge&logo=telegram&logoColor=white)](https://t.me/inceo_tech)
[![License](https://img.shields.io/badge/License-GPL--3.0-green?style=for-the-badge)](LICENSE)

[Official Website](https://inceomusic.github.io/) · [Download Latest Windows Release](https://github.com/inceo-tech/InceoMusic/releases/latest) · [Android App](https://github.com/inceo-tech/InceoMusic-Mobile) · [Join Telegram Channel](https://t.me/inceo_tech)

<br />
<img src="https://inceomusic.github.io/assets/showcase-windows.jpg" alt="Inceo Music Windows Showcase" width="100%" />

</div>

---

## Downloads

Get the latest ready-to-use Windows files from [**Releases**](https://github.com/inceo-tech/InceoMusic/releases/latest):

| File | Description | Recommended |
| :--- | :--- | :--- |
| **`inceo-music-setup-0.5.3.exe`** | Full Windows installer (Desktop & Start Menu shortcuts) | **Best for most users** |
| **`InceoMusic.exe`** | Standalone executable (run directly, no install needed) | Quick launch |
| **`inceo-music-portable-0.5.3.zip`** | Portable archive (carry on USB drive) | Portable use |

> Looking for the Android app? Download [**Inceo Music Mobile (APK)**](https://github.com/inceo-tech/InceoMusic-Mobile/releases/latest).

---

## Features

- **Native Performance** — Built in Rust (`eframe` / `egui` / `rodio` / `symphonia`) with low memory usage and smooth 60+ FPS UI.
- **YouTube Music Streaming** — Stream songs, browse Home/Explore/Charts, search, playlists, albums, artists, and synced lyrics.
- **Built-in Offline Folder Music Player** — Play your own local music folders **100% offline** with no internet and no sign-in required.
- **Smart Local Library** — Supports `.mp3`, `.m4a`, `.flac`, `.wav`, `.ogg`, `.opus`, `.aac`, `.alac`, and `.webm` with embedded album art and sidecar `.lrc` lyrics.
- **Audio Effects & Controls** — Equalizer, bass boost, reverb, playback speed/pitch, stereo controls, queue management, shuffle, and repeat.
- **Modern Desktop Experience** — 100% **Inceo Music** branding & logo across window, taskbar, tray icon, updater, release notes, logs, and installer; in-app Website/Telegram/GitHub links; mini player; global media hotkeys; dynamic blurred album-art backgrounds; custom themes.

---

## How to Use Offline Music Player

1. Open **Inceo Music** on Windows.
2. Click **Offline Music** in the left sidebar (works even with no internet or login).
3. Click **Add Folder** and select any folder containing your songs.
4. Enjoy playback with album art, search, shuffle, repeat, queue, EQ, and `.lrc` lyrics — your selected folders are saved automatically for next launch.

---

## Updates & Community

Join our official Telegram channel for new updates, APKs, EXE releases, and announcements:

**Telegram:** [https://t.me/inceo_tech](https://t.me/inceo_tech)

---

## Build from Source

Requires Rust (stable) and Visual Studio C++ Build Tools on Windows:

```powershell
cargo build --release --locked
```

Output executable: `target\release\ytm-rs.exe`

Automated Windows builds (`.exe`, installer, and portable `.zip`) are also configured via GitHub Actions in `.github/workflows/build-windows.yml`.

---

## Credits & License

- **Developer:** Manish Khator (Independent Musical Artist, Singer, Composer & Founder of *Dark Note Media*)
- **Website:** [manishkhator.netlify.app](https://manishkhator.netlify.app)
- **Telegram:** [https://t.me/inceo_tech](https://t.me/inceo_tech)
- **Connect:** [YouTube](https://www.youtube.com/@manishkhatorofficial) · [Instagram](https://www.instagram.com/manishkhator_) · [Spotify](https://open.spotify.com/artist/7qUpebgoki6srJ09zYWH0X) · [Apple Music](https://music.apple.com/in/artist/manish-khator/1802113254) · [JioSaavn](https://www.jiosaavn.com/artist/manish-khator-songs/,hWGMHS9IbQ_) · [X](https://x.com/imanishkhator) · [Facebook](https://www.facebook.com/profile.php?id=61574032775735)
- **License:** Distributed under the **GPL-3.0-only** license. See [LICENSE](LICENSE) for full details.
- Based on open-source software originally released under GPL-3.0. This app is not affiliated with or endorsed by Google or YouTube.
