<a href="https://tame.gg/projects/spotifast">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset=".github/readme/banner-still.svg">
    <img src=".github/readme/banner.svg" width="100%" alt="Spotifast. Spotify, native and fast. A pixel-art mini player with a sunset cover and a spectrum display.">
  </picture>
</a>

<div align="center">

# Spotifast

**A native Spotify client for Linux, macOS and Windows.**<br>Play music on your computer or control your phone and speakers with Spotify Connect.

[Install](#install) · [Setup](#setup) · [Marketplace](MARKETPLACE.md) · [Mini player](#mini-player) · [Guides](#guides)

</div>

This is [tame.gg’s fork](https://tame.gg/projects/spotifast) of [Spotifast](https://github.com/crmne/spotifast) by Carmine Paolino. It’s built in Rust with [egui](https://www.egui.rs) and [fastframe](https://fastframe.dev).

Click the **Spotifast badge beside Home** to open the [tame.gg Marketplace](MARKETPLACE.md). Choose Spicy Glow or Silk lyrics, apply a theme, import Spicetify colours or customize the player. The original Spotifast downloads and update feed do not include the marketplace.

**Playback requires Spotify Premium.** Free accounts can browse and search with a [shared Client ID](https://spotifast.rocks/getting-started/#sign-in) from a Premium user.

![Spotifast Home with playlists on the left, recommendations in the middle, the queue on the right and playback controls below](docs/screenshot.png)

<details>
<summary>Watch Spotifast in action</summary>

https://github.com/user-attachments/assets/a5f669ce-b3b7-4f8e-9933-976a78876c7e

</details>

## Install

### macOS with Homebrew

The [tame.gg tap](https://github.com/tame-gg/homebrew-tap#install-spotifast) installs Spotifast.app and the `spotifast` command on Apple silicon and Intel Macs.

```sh
brew tap tame-gg/tap
brew trust --cask tame-gg/tap/spotifast
brew install --cask tame-gg/tap/spotifast
```

The [0.19.0 build](https://github.com/tame-gg/homebrew-tap/releases/tag/spotifast-0.19.0) is ad-hoc signed and has not been notarized by Apple. If macOS blocks the first launch, [review the app in Privacy & Security](https://support.apple.com/guide/mac-help/mh40616/mac).

### Build from source

Install Rust 1.98 or later and the [build tools for your platform](docs/_guide/getting-started.md#build-from-source). Use this repository’s URL to install the **tame.gg fork**.

```sh
cargo install --locked --git https://github.com/tame-gg/spotifast
spotifast
```

For a ready-made installer, the [upstream download page](https://spotifast.rocks/download/) provides builds of the original Spotifast.

## Setup

1. In the [Spotify developer dashboard](https://developer.spotify.com/dashboard), choose **Create app**. Add `http://127.0.0.1:8989/login` as the redirect URI, select **Web API** and save.
2. Copy the **Client ID** into Spotifast. Choose **Sign in with Spotify** and approve library access in your browser.
3. Choose a player. Spotifast remembers your choice, and you can switch later in **Settings**.

| Player | Setup |
| --- | --- |
| **Spotify Soloist** | On supported platforms, select **Set up Soloist**. Follow the [key and download steps](https://spotifast.rocks/soloist/#setup), then open the device list in Spotify’s desktop app and select the name shown in Spotifast. |
| **Built-in player** | Choose **Use the built-in player** for local files, full queue editing and EQ. Open the device menu, choose **Set up playback here** and approve playback separately in your browser. |

## Your library and playback

- **Library and queue** · Search your playlists, Liked Songs, albums and podcasts. With the built-in player, right-click a selection and choose **Play next** to hear it after the current song.
- **Spotify Connect** · Open the device menu in the player bar to move playback between your computer, phone and speakers. For Sonos, enable local playback first.
- **Local files** · Point the built-in player to a folder in Settings to play local tracks that appear in your playlists.
- **Lyrics** · Press **L** to follow the current line or **F** for full screen. Spotifast uses Spotify lyrics when available and falls back to [LRCLIB](https://lrclib.net).
- **Desktop controls** · Use media keys and keyboard shortcuts, switch themes with your system and keep music playing from the tray on supported desktops.

## Mini player

Press **Ctrl+M** on Linux or Windows, or **Cmd+Shift+M** on macOS, to switch between the main window and the [mini player](https://spotifast.rocks/winamp/). Drag a Winamp 2 (`.wsz`) or Windows Media Player (`.wmz`) skin onto either window to install it.

<p align="center">
  <img src="docs/assets/images/winamp.png" width="320" alt="Spotifast mini player with the equalizer and playlist open">
</p>

Open **MilkDrop** from the visualizer button or the mini player’s **V** menu to see the music in a separate window. Double-click for full screen. With Soloist, [EQ and visualizer support](https://spotifast.rocks/soloist/#native-audio) varies by platform.

<details>
<summary>Preview MilkDrop</summary>

![MilkDrop visualizer displaying concentric patterns of light](docs/assets/images/milkdrop-poster.jpg)

[Presets and controls](https://spotifast.rocks/milkdrop/)

</details>

## Guides

| Topic | Upstream documentation |
| --- | --- |
| Setup and playback | [Getting started](https://spotifast.rocks/getting-started/) · [Soloist](https://spotifast.rocks/soloist/) · [Troubleshooting](https://spotifast.rocks/troubleshooting/) |
| Everyday use | [Shortcuts and controls](https://spotifast.rocks/using-spotifast/) · [Settings and files](https://spotifast.rocks/settings-and-files/) · [Performance](https://spotifast.rocks/make-it-even-faster/) |
| Account and data | [Privacy](https://spotifast.rocks/privacy/) · [How it connects](https://spotifast.rocks/how-it-connects/) · [Spotify limits](https://spotifast.rocks/what-spotify-allows/) · [Account safety](https://spotifast.rocks/what-is-spotifast/#account-safety) |

## Contribute

From a checkout of this repository, you can try the interface without a Spotify account.

```sh
cargo run --features demo -- --demo
```

Read the [contributing guide](CONTRIBUTING.md) before submitting changes. See [translations](docs/_reference/translating.md) for language coverage and [packaging](PACKAGING.md) for release builds.

## Credits and license

[Spotifast](https://github.com/crmne/spotifast) was created by Carmine Paolino and is distributed under the [MIT License](LICENSE). The built-in player uses [librespot](https://github.com/librespot-org/librespot). The interface uses [Inter](https://rsms.me/inter/) (OFL) and [Lucide](https://lucide.dev) icons (ISC).

Spotifast is independent of Spotify. Spotify is a trademark of Spotify AB.
