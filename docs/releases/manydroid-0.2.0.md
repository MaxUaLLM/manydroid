For games: more memory and threads when one is open, keys for the buttons on the screen, and a side bar.

To update, unpack the archive and start the new `manydroid`. Your devices, apps and data stay: they are not in the folder of the program. Stop running devices and start them again to give them the new version.

- **Mode for games**, by itself when a game is opened, or on or off for a device in its settings. A game gets up to eight threads and may use 1 GB for Java. Devices with ordinary apps take as much memory as before.
- **Keyboard for games**: ready keys for a MOBA (WASD and buttons), a racing game or an RPG. For exact places make your own map with Ctrl+Shift+F9 or the gamepad button.
- **Always landscape**, for apps that insist on standing.
- **A side bar** on the screen of a device: install an app, keys, rotate, sound, screenshot, frames per second, full screen. It is in the window on Windows as well.
- Apps that ask for an Android newer than 11 are allowed to try. `.apk+` archives can be installed.
- On notebooks with two graphics cards, Windows is asked for the fast one.

Good to know:

- The ready keys are at the places where such games mostly have their buttons. They were tried with a test app, not with a list of games.
- The window on Windows was only looked at under Wine. If something is wrong with it, [say so](https://github.com/MaxUaLLM/manydroid/issues).
- 3D games may crash, and [Roblox still does on a Radeon Vega 8](https://github.com/MaxUaLLM/manydroid/issues/1).
- There are no Google services, camera, Bluetooth and 32-bit libraries. Many banking apps and games with strong protection do not start.
- The programs are not signed, so Windows may ask before it runs them the first time.

Most of this is the work of Witnull in [droidgame](https://github.com/Witnull/droidgame), a fork of Manydroid. Based on [Tinydroid](https://github.com/zhinea/tinydroid) 0.11.5. Free for noncommercial use, see `LICENSE` and `NOTICE` in the archive. `openjdk-classes-src.tar.gz` is the source code of the OpenJDK classes in the Android image; you do not need it to run anything.
