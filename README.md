# Snowhush for GNOME

**English** · [Polski](README.pl.md) · [Русский](README.ru.md)

Soft snow on your GNOME desktop. It settles on the top edges of windows and piles up at the bottom of the screen. The cursor pushes drifts aside, dragged or shaken windows throw their snow off, and closed windows leave lumps that burst into powder.

A port of [Snowhush](https://github.com/mbezruchko/Snowhush) by Mykhailo Bezruchko (macOS and Windows) to GNOME on Wayland. The snow physics is his code, copied unchanged.

> Built with the help of AI. Tested on Ubuntu 26.04 with GNOME 50.

## Requirements

- GNOME Shell 46–51 on **Wayland**
- A GPU with OpenGL ES 3 (any Intel, AMD or NVIDIA driver from the last ten years)

## Install

Paste this into a terminal. It downloads the latest release, installs it and cleans up after itself:

```bash
T=$(mktemp -d) && curl -fsSL -o "$T/s.zip" https://github.com/wojtipek/snowhush-gnome/releases/latest/download/snowhush-gnome.zip && unzip -q "$T/s.zip" -d "$T" && bash "$T/snowhush-gnome/install.sh"; rm -rf "$T"
```

Then log out and back in. On Wayland, GNOME only loads new extensions at login.

The same command updates an existing installation to the latest version. You can also download `snowhush-gnome.zip` from [Releases](https://github.com/wojtipek/snowhush-gnome/releases) yourself, unzip it and run `install.sh`.

Everything goes into one folder, `~/.local/share/gnome-shell/extensions/snowhush-gnome@wojtipek`.

## Use

Open **Quick Settings** (top-right corner, where Wi-Fi and Bluetooth are) and find the **Snow** tile. Clicking the tile turns the snow on and off, and the arrow next to it opens the menu:

- **Snow**, **Autumn leaves**, **Rain** or **Cherry blossom**: what falls. On a switch, a gust clears what is lying around, then the new kind starts falling from the top. The tile changes its name and icon. Rain splashes on the windows and runs down their glass in drops
- **Mixed**: two weathers at once, for example snow with rain. When on, two are ticked, and ticking a third unticks the one picked longest ago
- **Accumulation**: where snow settles: **At the bottom of the screen**, **On windows** and **On the wallpaper** (snow lies on the slopes, roofs and branches in the wallpaper's picture; each can be turned off; rain still splashes at the bottom). Folded, the row shows small icons of where snow settles, or *Everywhere* / *Off*
- **Snowball fight** (with **Wallpaper depth** on): snowmen walk the wallpaper. Click one to throw a snowball at him. **Invite friends** copies a link; a friend copies it and picks **Join from clipboard**
- **Intensity**: a slider from 0 to 100%
- **Blow the snow away** (or **Blow the leaves away**, **Blow the petals away**; not shown with rain): a gust clears all the snow, including snow on windows on other workspaces
- **Options**: opens the settings window

The settings window (also under the extension in the *Extensions* app) has:

- **Melting**
- **Flakes over windows** (turn off to keep the flakes behind windows while the snow on their edges stays)
- **Behind windows**: snow only on the wallpaper
- **Sharper image**: draws at the full screen resolution instead of the GNOME scale (uses more GPU)
- **Visibility of what falls**: a slider from 10 to 100%; lower values make what falls more see-through
- **Halloween**: ghosts made of snow rise out of the drifts, jack-o'-lanterns glow in the snow and the cursor carries a candle. Choose from 30 October to 1 November (default), always, or off. Only with snow
- **New Year**: a decorated fir with presents stands in the snow, fireworks go up and the garland counts down the last ten seconds at midnight. Choose from 1 December to 8 January (default), always, or off. Only with snow
- **Wallpaper depth**: the picture's depth is read once per wallpaper (a few to a dozen or so seconds), flakes fall into it and snowmen walk it for snowball fights (on by default)
- **Wind**: strength (calm, 25–100%) and one of eight directions; blowing up slows the fall, blowing down speeds it up. **Random** brings a new wind every 45 seconds, **Reset** goes back to calm
- **Slower after 5 min idle**: after five minutes without mouse or keyboard the snow drops to 10 frames a second, and speeds up again when you're back
- **Pause when a window hides the snow**: with **Flakes over windows** off (or **Behind windows** on), the snow stops while a window covers the whole screen
- **Slower on battery**: fewer frames a second when unplugged (15 for calm snowfall, 30 at most)
- **Language**: automatic (follows the system) or any of the 15 languages below

The snow stops for fullscreen apps, the overview and the lock screen, and gets lighter in power-saver mode.

## Uninstall

```bash
bash ~/.local/share/gnome-shell/extensions/snowhush-gnome@wojtipek/uninstall.sh
```

This removes the extension, the engine and the settings. Nothing is left behind.

## Languages

The menu follows your system language: Polish (the base language), English (British), Russian, Spanish (Mexican), Portuguese (Brazilian), Catalan, German, Czech, Slovak, Ukrainian, Lithuanian, Hungarian, Croatian, Esperanto and Latin. Any other language gets Latin. You can also pick the language yourself under **Options → Language**.

Most of the translations were not written by native speakers. Corrections and new languages are welcome: they all live in one table in [`i18n.js`](extension/snowhush-gnome@wojtipek/i18n.js).

## How it works

Wayland doesn't let ordinary apps see other windows or the cursor, so the port has two parts:

```
GNOME Shell extension                           separate process
  scout.js      windows, cursor, monitors  ──►   snowhush-engine
  engine.js     starts the engine,                 snow-core   physics from Snowhush
                places its overlay windows         render.rs   OpenGL ES 3
  indicator.js  the Snow tile and menu             wl.rs       Wayland client
```

- **The engine** (Rust, with its own small PNG decoder) draws the snow into one transparent, click-through window per monitor. It loads the system's libwayland, EGL and OpenGL ES libraries at run time.
- **The extension** starts the engine as a trusted Wayland client (`Meta.WaylandClient`), so it can recognise the engine's windows. It keeps them above normal windows, out of the window list and off the focus chain, and places them over each monitor's work area.
- **The helper** (`helpers/`, `snowhush-helper`) runs what needs larger libraries: Depth Anything V2 Small (from Snowhush's `depth/`) to read the wallpaper's depth, the network for snowball fights with friends (`net/`) and the fonts for the words in a fight. The engine starts it only when needed.
- They talk over the engine's standard input, one line of text per command (see [`protocol.rs`](snow-engine/src/protocol.rs)).

`snow-core/src` is Snowhush's shared physics (`core/src`), copied unchanged. The Halloween pictures in `snow-engine/assets` and the shaders in `snow-engine/src/shaders` come from Snowhush too; the shaders are adapted to hide the snow behind windows. `scripts/sync-upstream.sh` pulls the latest version and runs its tests.

## Build from source

You need Rust (cargo), Node.js, `zip` and `glib-compile-schemas`.

```bash
./scripts/build.sh
```

This builds the engine, runs all the tests (the original physics tests, the protocol and the extension logic against mocks of GNOME) and puts the packages in `dist/`.

To try a change on your own computer without making a release:

```bash
./scripts/local.sh
```

This builds only the engine (in `/tmp/snowhush-build`), keeps the wallpaper helper you already have installed, and installs the result. Log out and back in to see it.

## Licence

The port's own code (the GNOME extension and the engine around the physics) is MIT, see [LICENSE](LICENSE). The physics (`snow-core/src`), the shaders and the Halloween pictures come from Snowhush © Mykhailo Bezruchko and are under [PolyForm Noncommercial 1.0.0](LICENSE-SNOWHUSH): free to use, share and change, but not to sell. So the whole package can't be sold either.
