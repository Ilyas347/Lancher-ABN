# ABN Launcher

A light Minecraft: Java Edition launcher for Windows, written in Rust with [Tauri](https://tauri.app).

> NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.

## What works (0.6.1)

- Create and play separate Vanilla, Fabric, Forge, NeoForge and Quilt instances; the right Java is downloaded for each version
- Home: a 3D world with an animated player, instance slots, and three scenes or your own background
- Instances page with all your instances
- Four ways to show instances: cards, icons, covers and rows
- Library for mods, resource packs, shaders, data packs and modpacks from Modrinth, and CurseForge when a key is set, filtered by mod loader
- Mods list with icons, authors, versions and updates
- Export an instance as `.mrpack` for friends, and import one
- Right-click menu, 3D icons drawn from the textures of your own copy of the game (nothing from the game is shipped), plus your own pictures, instance copies, desktop shortcuts, notes, screenshots, version change
- Skins page with a 3D preview
- Play styles (Survival, Hardcore, PvP) that install performance mods
- Servers on your own computer: create Paper, Fabric or Vanilla servers, or import a copy of a server folder you already have
- Per server: processor, memory, TPS and disk use, console, players with their skins (OP, kick, ban, IP ban), plugins or mods, settings, and a picture that becomes `server-icon.png`
- Public address for friends through [Playit.gg](https://playit.gg) with your own free account
- English and Arabic

An account that owns the game is needed to play. Without one, instances can start Mojang's official demo, with mods too.

## Microsoft sign-in

Sign-in stays off until `src-tauri/client_id.txt` holds an application ID approved by Mojang:

1. In the Azure portal open **App registrations > New registration**, and choose **Personal Microsoft accounts only**.
2. Under **Authentication**, turn on **Allow public client flows**. No secret is needed.
3. Request access to the Minecraft API with Mojang's form: <https://aka.ms/mce-reviewappid>
4. After approval, put the *Application (client) ID* in `src-tauri/client_id.txt` and rebuild. The ID is public, not a password.

## CurseForge

Get an API key at <https://console.curseforge.com/>. Save it as `curseforge_key.txt` in the data folder, or set `ABN_CURSEFORGE_KEY` when building. Do not commit it.

## Forge

Forge and NeoForge are installed by running their own official installers. The Forge team asks that automated installs support the project: <https://www.patreon.com/LexManos/>. The launcher shows this link when Forge is chosen.

## Servers

Every server owner must accept the [Minecraft EULA](https://aka.ms/MinecraftEULA); the launcher asks for this and never accepts it by itself. Imported Forge and NeoForge servers can run, but new ones can not be created yet. Closing the launcher stops and saves running servers first.

## Build

Needs Rust, Node.js and the Visual Studio C++ build tools.

```
npm install
npm run build
```

If the project folder has a long path, set `CARGO_TARGET_DIR` to a short one. Tests: `cargo test` in `src-tauri`.

| Path | Contents |
| --- | --- |
| `ui/` | The interface: plain HTML, CSS and JavaScript, no build step |
| `src-tauri/src/mc.rs` | Downloads and starts the game |
| `src-tauri/src/loader.rs` | Fabric, Forge, NeoForge and Quilt |
| `src-tauri/src/content.rs` | Library, updates, modpack import and export |
| `ui/servers.js` | The Servers section |
| `src-tauri/src/servers.rs` | Creates, runs and manages servers |
| `src-tauri/src/playit.rs` | Public addresses. Downloads the official Playit agent when first used and checks its SHA-256 |
| `src-tauri/src/skins.rs` | Skins |
| `src-tauri/src/auth.rs` | Microsoft sign-in |
| `src-tauri/src/store.rs` | Settings, instances and accounts on disk |
| `brand/` | Logo sources, and the Blender scripts that draw the lobby scenes, the stand, the loader logos and the icons shown before a game is downloaded (`brand/logos` holds the Modrinth and CurseForge outlines from Simple Icons, CC0; the marks belong to their owners) |

Data is kept in `%APPDATA%\ABNLauncher`. Set `ABN_DATA_DIR` to use another folder.

## Credits

Player motion: [Minecraft Idle and Walking animation](https://sketchfab.com/3d-models/minecraft-idle-and-walking-animation-a3f0270cc1ef42d59be153204d03b0f8) by Osk1, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), resampled and applied to our own player model.

## License

The code is under [GPL-3.0](LICENSE): you may change and share it if you keep the notices and publish your source. The ABN name and logo are not covered, see [TRADEMARK.md](TRADEMARK.md).
