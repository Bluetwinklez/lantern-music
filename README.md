<p align="center">
  <img src="docs/assets/images/logo.svg" alt="Lantern Music logo" width="96" height="96">
</p>

<h1 align="center">Lantern Music</h1>

<p align="center"><strong>Your Spotify library in a fast, native desktop player.</strong><br>
No browser engine, a light memory footprint, and an instant start.</p>

<p align="center">
  <a href="#install"><strong>Install</strong></a> ·
  <a href="#features">Features</a> ·
  <a href="#first-start">First start</a> ·
  <a href="docs/_guide/using-lantern-music.md">User guide</a> ·
  <a href="#credits">Credits</a>
</p>

<p align="center">
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Built_with-Rust-FFC861" alt="Built with Rust"></a>
  <a href="#install"><img src="https://img.shields.io/badge/Windows-x64-17395A" alt="Windows x64"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-FFC861" alt="MIT license"></a>
</p>

Lantern Music is a desktop music player for your Spotify account, written in
Rust with [egui](https://www.egui.rs). It plays through the built-in
[librespot](https://github.com/librespot-org/librespot) player (or Spotify's
optional Soloist player), so there is no web view behind the window. It is
installed and kept up to date by **Lantern**, the Bluetwinklez app launcher,
and it can also update itself from this repository's signed releases.

**Playback needs Spotify Premium.** A free account can browse and search, but
Spotify does not let third-party players stream to it.

Lantern Music is an independent project. It is not affiliated with or
endorsed by Spotify AB; Spotify is a trademark of Spotify AB.

## Features

| | What you get |
|---|---|
| **Library and search** | Playlists, Liked Songs, albums, artists, podcasts and episodes; search the catalogue; create, rename and reorder your own playlists; upcoming albums and pre-saves on artist pages. |
| **Your profile** | Choose **Profile** in the avatar menu: your picture, plan, followers, public playlists, the artists you follow, and your top artists and songs. |
| **Sleep timer** | The moon button in the player bar pauses the music after 5 to 90 minutes, or at the end of the current song. |
| **34 themes, offline** | 22 palettes bundled with Lantern Music (Ayu, Cobalt2, Dayfox, Everforest, GitHub, Gruvbox, Horizon, Kanagawa, Night Owl, Nightfox, One, Oxocarbon, Palenight, Solarized, Synthwave 84) plus 12 shared ones (Catppuccin, Dracula, Nord, Rosé Pine, Tokyo Night and more). Separate themes for light and dark mode, custom JSON palettes, and Spicetify colour schemes imported from the online theme store. |
| **Spotify Connect** | Play on this computer or control your other devices, Google Cast speakers and groups included. |
| **Queue and radio** | Play next, add to queue, reorder; radio from any song, album, artist or playlist. |
| **Lyrics** | Spotify lyrics when available, LRCLIB as fallback, full-screen lyrics. |
| **Equalizer and visualizers** | A ten-band EQ, spectrum and waveform behind the player bar, and MilkDrop music visuals. |
| **Winamp mini player** | Classic `.wsz` and Windows Media Player `.wmz` skins with an equalizer and playlist window. |
| **Desktop integration** | Media keys, taskbar controls, tray, start with Windows, `spotify:` links open here. |
| **16 languages** | Every message is translated into German, Spanish, French, Italian, Japanese, Korean, Dutch, Polish, Portuguese (Brazil and Portugal), Russian, Swedish, Turkish, Ukrainian and Chinese (Simplified and Traditional). |

## Install

**With Lantern (recommended).** Open Lantern, find **Lantern Music** in the
catalogue and choose **Install**. Lantern checks the installer against its
signed catalogue and the release's `SHA256SUMS.txt`, and updates it for you.

**By hand.** Download `lantern-music-<version>-windows-x64.msi` from the
[latest release](https://github.com/Bluetwinklez/lantern-music/releases/latest)
and run it. It installs for your user only, with no administrator rights.
The installer is not Authenticode-signed, so Windows SmartScreen may ask you
to confirm it; compare its SHA-256 with `SHA256SUMS.txt` first if you like.

**Updates.** Lantern Music checks this repository's releases and installs
signed updates in the background; `checksums.txt.sig` is an Ed25519 signature
the app verifies against the key built into it
(`assets/update-public-key.hex`). Turn this off under **Settings → Updates**.

## First start

1. Register Lantern Music with Spotify: in the
   [Spotify developer dashboard](https://developer.spotify.com/dashboard),
   choose **Create app**, set the redirect URI to
   `http://127.0.0.1:8989/login` and tick **Web API**. Copy the Client ID.
   ([Step-by-step guide](docs/_guide/getting-started.md#make-a-spotify-app))
2. Paste the Client ID into Lantern Music and choose **Sign in with Spotify**.
3. To listen on this computer, open the device menu in the player bar and
   choose **Set up playback here**. Your computer then appears in Spotify
   Connect as **Lantern Music**.

Your sign-ins stay in Windows' protected credential store.

## Documentation

- [Using Lantern Music](docs/_guide/using-lantern-music.md): every feature, the
  profile page and the sleep timer included.
- [Settings and files](docs/_reference/settings-and-files.md): where settings
  live, custom themes, and the bundled palettes.
- [Troubleshooting](docs/_guide/troubleshooting.md) and
  [privacy](docs/_reference/privacy.md).

## Building from source

You need Rust (the version pinned in `rust-toolchain.toml`) and, on Windows,
Visual Studio's C++ build tools and `vcpkg install glew:x64-windows-static`.

```powershell
cargo build --release
```

Releases are built by `.github/workflows/release.yml` from a `v*` tag.

## Credits

Lantern Music is built on [**Spotifast**](https://github.com/crmne/spotifast)
by **Carmine Paolino**, released under the MIT License, and on his
[fastframe](https://github.com/crmne/fastframe) libraries. Most of what makes
this player fast and complete is his work; see [NOTICE](NOTICE) for details.
It also stands on [librespot](https://github.com/librespot-org/librespot),
[egui](https://www.egui.rs) and [projectM](https://github.com/projectM-visualizer/projectm).
The bundled palettes adapt the colour schemes credited in
[`assets/themes/CREDITS.md`](assets/themes/CREDITS.md).

## License

MIT. See [LICENSE](LICENSE).
