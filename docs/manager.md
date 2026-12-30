# The manager

`manydroid` makes, starts and controls devices. The page, the command line and the MCP server do the same things to the same folders, so you can use all three at once.

## The page

`manydroid` opens http://localhost:9100. Another port: `manydroid ui --port 9200`. `--no-browser` leaves the browser alone. Only this computer reaches the page, and other sites that are open in your browser cannot use it.

Devices go on when the page and the manager are closed. The manager has to run for one thing only: devices with "Start again if it stops by itself" are started again by it, also after the computer was restarted.

- Click a phone to use it at full size, with its snapshots and its log beside it.
- Click the tape to select it. The bar at the bottom works on everything selected.
- Drop APKs on the page to install them on the selected devices.
- "Control together": taps and swipes on a selected phone go to all selected ones, at the same place on the screen. They should have the same screen size.

A split app (`.xapk`, `.apks`, `.apkm`, `.apk+`) restarts the device for a moment when it is installed.

## Settings of a device

| | |
|---|---|
| `size`, `dpi` | the screen, such as `720x1280` and `320` |
| `locale` | language and country, such as `pt-BR` |
| `proxy` | `http://user:password@host:port`. An `@` in the password is `%40` |
| `network` | `false`: apps have no internet |
| `restart` | `true`: start it again when it stops by itself |
| `graphics` | `gpu`, `cpu` or `auto` |
| `game` | the mode for games: `on`, `off` or `auto`, which turns it on when a game is opened |
| `keys` | a keyboard for games: `moba`, `racing` or `rpg` |
| `landscape` | `true`: the screen always lies |
| `fps` | the frame rate |
| `memory` | above so many MB, unused memory is packed (50) |
| `note` | a word for yourself |

    manydroid set 'test-*' proxy=http://me:secret@10.0.0.5:8080 locale=pt-BR
    manydroid set test-3 proxy=              # take it away again

They count from the next start.

## Where everything is

In `~/.local/share/manydroid` on Linux and in `%LOCALAPPDATA%\Manydroid` on Windows, or where `MANYDROID_HOME` says:

    devices/test-1/config.json    its settings and ports
    devices/test-1/data           apps and their files
    devices/test-1/snapshots
    devices/test-1/log.txt
    templates/

To keep a device, copy its folder while it is off. `manydroid delete` removes the folder for good.

A template and a snapshot are full copies. On Btrfs, XFS and other file systems that can share blocks they take room only for what changes later.

## Tools for agents

`manydroid mcp` speaks the Model Context Protocol on standard input and output, and `http://localhost:9100/mcp` does the same while the page is open.

| Devices | Apps | Screen |
|---|---|---|
| `list_devices` | `install_app` | `read_screen` |
| `create_devices` | `uninstall_app` | `screenshot` |
| `configure_devices` | `list_apps` | `tap` |
| `start_devices`, `stop_devices` | `open_app` | `swipe` |
| `delete_devices`, `clone_device` | `shell` | `type_text` |
| `save_template`, `delete_template`, `snapshot` | `read_log` | `press_key` |

Where a tool takes `devices`, that is a name, several with commas, `test-*`, `all`, `running` or `stopped`. An agent can delete devices and read files that you tell it to install, so give it to one you trust.

## adb

Each device listens on a port of its own on this computer: `manydroid list` shows which. `adb install`, `push`, `pull`, `logcat` and `forward` work as on a phone; [usage.md](usage.md#developing-with-adb) lists the commands.

## Building

    tools/package.sh out            # Linux
    tools/package.sh out windows    # Windows, built on Linux
    PROFILE=quick tools/package.sh out     # builds in a minute or two, runs a few per cent slower

Linux needs Rust, Clang and lld. The Windows version also needs `rustup target add x86_64-pc-windows-gnu` and `pip install --require-hashes -r tools/dev/zig.txt`. The system image comes from the release of Tinydroid that this version is based on, and its checksum is checked. With `javac` and an Android SDK (`ANDROID_HOME`), the script puts the Java part of Manydroid into it; without them it says that the one of Tinydroid stays, and `--force-landscape` does not work then. To build the image and the Java part yourself, see [building.md](building.md).

`cargo test -p manydroid -p tinydroid -p tinydroid-core` runs the small tests, `python3 tests/many.py out/manydroid-linux-x86_64 app.apk` the large one, with real devices.
