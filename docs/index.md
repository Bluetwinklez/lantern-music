---
layout: home
title: Lantern Music
markdown_styles: false
description: A lightweight Spotify client for Linux, macOS and Windows, with a ten-band equalizer, Winamp skins and MilkDrop. Free, open source, no browser engine.
seo:
  title: "Lantern Music: Lightweight Spotify Client for Linux, Mac, Windows"
  full_title: true
  share_title: "Lantern Music: Spotify, native and fast."
  share_description: A lightweight Spotify client for Linux, macOS and Windows, with an equalizer, Winamp skins and MilkDrop.
  image:
    path: /assets/images/social-card.png
    alt: "Lantern Music: Spotify, native and fast. A desktop app with an equalizer, Winamp skins and MilkDrop, with the Lantern Music window below showing its Home page."
    width: 1200
    height: 630
permalink: /
hero:
  logo: {src: /assets/images/logo.svg, alt: "", width: 72, height: 72, size: 72}
  name: "Lantern Music:"
  text: "Spotify, native and fast."
  tagline: Spotify's desktop app runs inside a copy of Chromium. Lantern Music is a lightweight Spotify client for Linux, macOS and Windows, written in Rust, with a ten-band equalizer, Winamp skins and MilkDrop built in.
  download:
    macos: https://github.com/Bluetwinklez/lantern-music/releases/download/v0.18.0/lantern-music-v0.18.0-macos-universal.dmg
    windows: https://github.com/Bluetwinklez/lantern-music/releases/download/v0.18.0/lantern-music-v0.18.0-x86_64-pc-windows-msvc.msi
    windows_arm: https://github.com/Bluetwinklez/lantern-music/releases/download/v0.18.0/lantern-music-v0.18.0-aarch64-pc-windows-msvc.msi
    linux_command: curl -fsSL https://raw.githubusercontent.com/Bluetwinklez/lantern-music/main/docs/install | sh
  actions:
    - star: true
    - sponsor: true
  note: Built with [fastframe](https://fastframe.dev).
---

{::nomarkdown}
{% include lantern-music/home.html %}
{:/nomarkdown}

<script type="application/ld+json">
{"@context":"https://schema.org","@type":"SoftwareApplication","name":"Lantern Music","url":"https://github.com/Bluetwinklez/lantern-music","downloadUrl":"https://github.com/Bluetwinklez/lantern-music/blob/main/docs/_guide/download.md","softwareVersion":"{{ site.lantern_music_version }}","operatingSystem":"Linux, macOS, Windows","applicationCategory":"MultimediaApplication","softwareRequirements":"Spotify Premium for playback","license":"https://github.com/Bluetwinklez/lantern-music/blob/main/LICENSE","isAccessibleForFree":true,"offers":{"@type":"Offer","price":"0","priceCurrency":"USD"},"image":"https://github.com/Bluetwinklez/lantern-music","screenshot":["https://raw.githubusercontent.com/Bluetwinklez/lantern-music/main/docs/assets/images/home/home-light.webp","https://raw.githubusercontent.com/Bluetwinklez/lantern-music/main/docs/assets/images/home/home-dark.webp"],"author":{"@type":"Person","name":"Carmine Paolino","url":"https://paolino.me"}}
</script>
