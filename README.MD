<details>
<summary>Languages</summary>

[Deutsch](docs/i18n/README.de.md) · [Español](docs/i18n/README.es.md) · [Français](docs/i18n/README.fr.md) · [日本語](docs/i18n/README.ja.md) · [中文](docs/i18n/README.zh-CN.md)

</details>

# Femi Market

Femi Market is a local software environment that ships with one screen: a chat. Every other screen is a declarative HCL file written, tested, and rendered directly on your device.

[App Store](https://apps.apple.com/us/app/femi-market/id6842179836) · [Google Play](https://play.google.com/store/apps/details?id=market.femi) · [Releases](https://github.com/...)

![Recurring Subscriptions Tracker](docs/screenshots/en.png)

## How it works

1. **Pages are files.** The app includes a native reader made of general building blocks (layout parts, state steps, calls, and value functions). It turns plain `.hcl` files on the device into native screens across macOS, Web, Android, and iOS.
2. **One shipped screen.** Only the chat interface ships with the app. Tools, editors, and workspaces are files written on the device by the model or by hand.
3. **On-device loop.** The model loop runs inside the app with no middle server. Your API key stays on the device and talks directly to the model provider.
4. **Built-in verification.** The model inspects the open screen as structured text (`look`), checks block definitions on demand (`grammar`), interacts with live controls (`press`, `type`, `drag`), and views rendered frames (`see`). Disabled or hidden controls cannot be triggered.
5. **Errors as text.** Invalid expressions or runtime mistakes are caught at evaluation, recorded on the page instead of crashing the process, and returned to the model as plain text so they can be fixed in place.
6. **Local state and undo.** Data and chat history are stored locally on the device. Before each request runs, the current files and state are snapshotted so **Undo** restores both the screen and its data.

## Platforms

Built from shared multiplatform code for:

- macOS (Desktop)
- Web
- Android
- iOS

## Running locally

```bash
# Desktop
./gradlew :app:desktopApp:run

# Tests (no-model cross-platform verification)
./gradlew check
```

Enter your API key inside the chat screen to build or modify pages.

## Project structure

- `app/shared/src/commonMain/kotlin/market/femi/ui` — HCL parser, value evaluator, layout renderer, block grammar definitions, and semantic event runner.
- `app/shared/src/commonMain/kotlin/market/femi/FirstPage.kt` — The single shipped `.hcl` chat interface and local checkpoint storage.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).