<img src="docs/images/wall-light.png" alt="Eleven devices in the browser: two games of 2048 selected and controlled together, a text editor, a notes app, a file manager, a tablet, and two that are off">

# Manydroid

Many small Androids on one computer, side by side, in a browser tab. No virtual machines and nothing to switch on in the BIOS. An empty device takes about 5 MB of memory and starts before you have let go of the mouse.

It is a fork of [Tinydroid](https://github.com/zhinea/tinydroid), which runs Android apps the way Wine runs Windows programs. Tinydroid does that for one device and leaves released apps to human fingers. Manydroid takes both limits away and adds what you need once there is more than one phone on the shelf.

[Read this in Russian](README.ru.md)

## What you get

**A shelf of phones.** Make fifty devices at once, from nothing or from a template with your apps already in it. Each has its own apps, data, screen size, language and proxy. The strip of tape on a phone is yellow while it runs, white when it is off and red if it fell over.

**One hand for all of them.** Select a few, turn on "Control together", and a tap or swipe on one happens on every one.

**A way back.** Take a snapshot before you try something and restore it afterwards. Clone a device with everything in it.

**adb without exceptions.** Every device has its own port. `input`, `uiautomator dump` and `monkey` work in every app, not only in debuggable ones.

**One MCP server for the whole shelf.** An agent can create devices, install apps, read the screen as text, tap by label, type, and look at pictures when text is not enough.

**A mode for games.** It turns itself on when you open one: more memory, more threads, the graphics card for drawing. Other devices stay as small as they were. WASD and the rest of the keyboard press the buttons on the screen: take a ready set for a MOBA, a racing game or an RPG, or put the keys where you want them. [Game mode](docs/usage.md#game-mode-and-graphics)

## Install

You need 64-bit Linux with glibc 2.35 or newer, or Windows 10 (1803) or newer.

- Linux: [manydroid-linux-x86_64.tar.xz](https://github.com/MaxUaLLM/manydroid/releases/latest/download/manydroid-linux-x86_64.tar.xz)
- Windows: [manydroid-windows-x86_64.zip](https://github.com/MaxUaLLM/manydroid/releases/latest/download/manydroid-windows-x86_64.zip)

Unpack it and start `manydroid`. The page opens at http://localhost:9100. The programs are not signed, so Windows may ask before it runs them the first time.

### Build it yourself

On Linux, with Rust, Clang and lld installed:

```sh
git clone https://github.com/MaxUaLLM/manydroid
cd manydroid
tools/package.sh out
```

That fetches the Android image from Tinydroid's release (36 MB), builds the programs and leaves `out/manydroid-linux-x86_64`, ready to run. `tools/package.sh out windows` builds the Windows version, also on Linux. [How to build it](docs/manager.md#building)

## From a terminal

```sh
manydroid new 10 --name test size=720x1280
manydroid start all
manydroid install app.apk --to all
manydroid open 'test-*' org.example.app
manydroid shell test-1,test-2 "dumpsys battery"

manydroid template test-1 ready        # keep it with everything in it
manydroid new 40 --from ready
```

Or with plain adb, on the port that the page and `manydroid list` show:

```sh
adb connect localhost:5701
adb -s localhost:5701 shell input tap 360 640
```

## For an agent

```sh
claude mcp add manydroid -- /path/to/manydroid mcp
```

Other clients take the same command, or `http://localhost:9100/mcp` while the page is open:

```json
{ "mcpServers": { "manydroid": { "command": "/path/to/manydroid", "args": ["mcp"] } } }
```

`read_screen` answers with lines such as `(384, 78) TextView "Edit" [tap]`, so a small local model without eyes can work with ordinary apps. Games draw everything themselves; for those there is `screenshot`. [All tools](docs/manager.md#tools-for-agents)

## How much it takes

Measured on Linux with a quick build, as resident memory:

| | |
|---|---|
| 20 devices on the home screen | 102 MB together |
| Starting those 20 | 0.2 s |
| A text editor or a notes app | 9 to 13 MB each |
| 2048, which draws with OpenGL | 60 to 76 MB each |

Heavy games want far more, and the processor gives out before the memory does.

## What does not work

- It is Android 11, and it will stay that. No camera, no Bluetooth, no 32-bit libraries.
- There are no Google services. Apps that insist on them, or on a certified phone, do not start. That includes many banking apps and games with strong protection. Manydroid says what it is and does not pretend to be another phone.
- A proxy has to be an HTTP proxy. Datagrams (QUIC, voice calls) cannot go through one, so with a proxy they go nowhere instead of around it. Web pages inside apps cannot log in to a proxy that wants a password.
- `run-as` opens the data of debuggable apps only. The files of all apps are on your disk anyway, in the folder of the device.
- The Windows version is young. If something breaks there, [say so](https://github.com/MaxUaLLM/manydroid/issues).

What Tinydroid can and cannot do holds here as well: [its list of 368 apps](docs/apps.md), [its limitations](docs/usage.md#limitations).

## Whose work this is

The hard part, an Android runtime in 50 MB, is the work of [the Tinydroid authors](https://github.com/zhinea/tinydroid). They limited it to one device and to apps under development on purpose, and they have nothing to do with this fork: please do not send them its bugs. The ready sets of keys, the side bar and much of the tuning for games come from [droidgame](https://github.com/Witnull/droidgame) by Witnull. If Manydroid is useful to you, [sponsor them](https://github.com/sponsors/zhinea).

Several devices are for testing, for keeping accounts of your own apart, for research and for play. What you do with them is between you and the services you use; many ban accounts for automation.

## License

[PolyForm Noncommercial 1.0.0](LICENSE), the license of Tinydroid. Personal, educational and other noncommercial use is free. For business use you need a license from the Tinydroid authors, whose address is in [NOTICE](NOTICE) together with the licenses of everything else in here.

Android is a trademark of Google LLC. This project has no connection with Google.
