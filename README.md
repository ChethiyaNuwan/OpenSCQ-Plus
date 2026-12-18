<div align="center">

<img src="docs/images/logo.png" width="112" alt="">

# OpenSCQ+

**Control your Soundcore speaker, earbuds or headphones without the official app.**

No account, no AI features, no analytics, and no internet permission on Android.

[![Release](https://img.shields.io/github/v/release/Crescentric-Labs/OpenSCQ-Plus?color=4F4BBF)](https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Crescentric-Labs/OpenSCQ-Plus/total?color=4F4BBF)](https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases)
[![Build](https://github.com/Crescentric-Labs/OpenSCQ-Plus/actions/workflows/build.yml/badge.svg)](https://github.com/Crescentric-Labs/OpenSCQ-Plus/actions/workflows/build.yml)
[![License](https://img.shields.io/badge/license-GPL--3.0--or--later-4F4BBF)](LICENSE.txt)

<a href="https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases/latest/download/openscqplus-android-arm64-v8a.apk"><img src="docs/images/download-android.svg" width="220" alt="Download for Android"></a>
<a href="https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases/latest/download/openscqplus-gui-installer-windows-x86_64.exe"><img src="docs/images/download-windows.svg" width="220" alt="Download for Windows"></a>
<a href="https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases/latest/download/openscqplus-gui-macos-arm64.dmg"><img src="docs/images/download-macos.svg" width="220" alt="Download for macOS"></a>
<a href="https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases/latest/download/openscqplus-gui-linux-x86_64"><img src="docs/images/download-linux.svg" width="220" alt="Download for Linux"></a>

Downloads per platform:

[![Android downloads](https://img.shields.io/github/downloads/Crescentric-Labs/OpenSCQ-Plus/openscqplus-android-arm64-v8a.apk?label=Android&displayAssetName=false&color=4F4BBF)](https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases)
[![Android 32-bit downloads](https://img.shields.io/github/downloads/Crescentric-Labs/OpenSCQ-Plus/openscqplus-android-armeabi-v7a.apk?label=Android%2032-bit&displayAssetName=false&color=4F4BBF)](https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases)
[![Windows downloads](https://img.shields.io/github/downloads/Crescentric-Labs/OpenSCQ-Plus/openscqplus-gui-installer-windows-x86_64.exe?label=Windows&displayAssetName=false&color=4F4BBF)](https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases)
[![macOS downloads](https://img.shields.io/github/downloads/Crescentric-Labs/OpenSCQ-Plus/openscqplus-gui-macos-arm64.dmg?label=macOS&displayAssetName=false&color=4F4BBF)](https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases)
[![Linux downloads](https://img.shields.io/github/downloads/Crescentric-Labs/OpenSCQ-Plus/openscqplus-gui-linux-x86_64?label=Linux&displayAssetName=false&color=4F4BBF)](https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases)

[Older 32-bit Android](https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases/latest/download/openscqplus-android-armeabi-v7a.apk) · [All files and command line builds](https://github.com/Crescentric-Labs/OpenSCQ-Plus/releases)

<br>

<img src="screenshots/android-devices.png" width="240" alt="Device list with battery and disconnect">
<img src="screenshots/android-dashboard.png" width="240" alt="Equalizer and light effects">
<img src="screenshots/android-colors.png" width="240" alt="Color picker">

<br>

<img src="screenshots/desktop-list.png" width="240" alt="Desktop device list with battery, power off and disconnect">
<img src="screenshots/desktop-dash.png" width="240" alt="Desktop dashboard with play controls and volume">
<img src="screenshots/desktop-colors.png" width="240" alt="Desktop light colors">

<img src="screenshots/desktop-eq.png" width="366" alt="Desktop equalizer">

</div>

OpenSCQ+ is free software built on [OpenSCQ30](https://github.com/Oppzippy/OpenSCQ30) by Kyle Scheuing. It is not affiliated with, or endorsed by, Anker or Soundcore.

Android, Windows, macOS and Linux share the same screens. The home screen widget is Android only. The macOS app is not notarized, so the first time, right click it and choose **Open**.

**Can't connect?** Only one app can control a device at a time. Close the Soundcore app and OpenSCQ+ on your other phones and computers, then try again. On Windows and macOS, closing the window keeps OpenSCQ+ running, so use **Quit** from the tray or menu bar.

## Features

- A dashboard per device: volume, playback, sound modes, equalizer and lights in one place
- Play, pause and skip for whatever is playing: press play twice for the next track, three times for the previous one
- Equalizer with presets, custom profiles, import and export
- Light effects, brightness and colors: hold an effect (or right-click on a computer) to change its colors, and pick several to change them together
- Battery and charging status, power off, and disconnect from the device list
- Dual connections: see which phone or computer is playing, and connect, disconnect or forget saved ones
- On macOS, a menu bar panel with battery, play controls, volume, Bass Up and the lights, which stays when the window is closed
- On Windows, an icon next to the clock which opens a panel with the same controls, and stays when the window is closed
- On Android, a resizable home screen widget, from just the battery up to full controls
- On Android, finds which Soundcore model you are pairing from its Bluetooth name

What is available depends on the device.

For the play buttons, macOS asks you to allow OpenSCQ+ under **System Settings > Privacy & Security > Accessibility**, and Linux needs [playerctl](https://github.com/altdesktop/playerctl).

## Supported devices

Most of the support below comes from OpenSCQ30. The Android app has been tested on real hardware with the Soundcore Boom 2 Plus.

<details>
<summary>Show all supported models</summary>

| Model  | Name                         |
| ------ | ---------------------------- |
| A3004  | Soundcore Q20I               |
| A3005  | Soundcore Q11i               |
| A3027  | Soundcore Life Q35           |
| A3028  | Soundcore Q30 / Life Q30     |
| A3029  | Soundcore Life Tune          |
| A3030  | Soundcore Life Tune Pro      |
| A3031  | Soundcore Vortex             |
| A3033  | Soundcore Life 2 Neo         |
| A3035  | Soundcore Space One          |
| A3040  | Soundcore Space Q45          |
| A3062  | Soundcore Space One Pro      |
| A3116  | Soundcore Motion+            |
| A3134  | Soundcore Boom 2 Plus        |
| A3330  | Soundcore C30i               |
| A3388  | Soundcore AeroClip           |
| A3876  | Soundcore V20i               |
| A3909  | Soundcore Liberty 2 Pro      |
| A3926  | Soundcore Life Dot 2S        |
| A3930  | Soundcore Liberty 2 Pro+     |
| A3931  | Soundcore Life Dot 2 NC      |
| A3933  | Soundcore Life Note 3        |
| A3935  | Soundcore Life A2 NC         |
| A3936  | Soundcore Space A40          |
| A3939  | Soundcore Life P3            |
| A3944  | Soundcore Life P2 Mini       |
| A3945  | Soundcore Life Note 3S       |
| A3947  | Soundcore Liberty 4 NC       |
| A3948  | Soundcore A20i               |
| A3949  | Soundcore P20i / P25i / R50i |
| A3951  | Soundcore Liberty Air 2 Pro  |
| A3952  | Soundcore Liberty 3 Pro      |
| A3953  | Soundcore Liberty 4          |
| A3954  | Soundcore Liberty 4 Pro      |
| A3955  | Soundcore P40i               |
| A3957  | Soundcore Liberty 5          |
| A3959  | Soundcore P30i / R50i NC     |
| A3968  | Soundcore Sport X20          |
| D1101  | Soundcore C50i               |
| D1202  | Soundcore P31i               |
| D1202C | Soundcore R60i NC            |
| D1301  | Soundcore Sleep A30          |
| D1402  | Soundcore Space 2            |

</details>

To ask for a device, see [docs/request-soundcore-device.md](docs/request-soundcore-device.md).

## Privacy

OpenSCQ+ talks to your device over Bluetooth and stores its settings on your phone or computer. It does not collect or send any data.

## Building

- Android: [docs/build-android.md](docs/build-android.md)
- Windows: [docs/build-windows.md](docs/build-windows.md)
- macOS: [docs/build-macos.md](docs/build-macos.md)
- Linux: [docs/build-linux.md](docs/build-linux.md)

`just test` runs the unit and integration tests.

## Releasing

1. Once, add the repository secrets `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS` and `ANDROID_KEY_PASSWORD`. Keep the keystore safe: updates must be signed with the same key.
2. Set the version in `android/app/build.gradle.kts` (and raise `versionCode`), `gui/Cargo.toml`, `packaging/macos/Info.plist` and `packaging/windows/setup.iss`.
3. Push a tag such as `v1.0.0`. The build workflow drafts a release with every file attached.
4. Check the draft and publish it.

## Contributing

Bug reports and pull requests are welcome, see [CONTRIBUTING.md](CONTRIBUTING.md). To report a security problem, see [SECURITY.md](SECURITY.md).

## License and credits

[GPL-3.0-or-later](LICENSE.txt).

- [OpenSCQ30](https://github.com/Oppzippy/OpenSCQ30), Copyright (C) Kyle Scheuing and contributors: the device support this app is built on
- [murkl's fork](https://github.com/murkl/OpenSCQ30): Boom 2 Plus work

Soundcore and Anker are trademarks of Anker Innovations.
