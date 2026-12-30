The first release of Manydroid: many small Androids on one computer, in a browser tab.

Unpack the archive for your system and start `manydroid`. The page opens at http://localhost:9100.

- Make, start, clone and delete devices in bulk, from nothing or from a template.
- Control several devices together: a tap on one happens on all of them.
- Snapshots, and a proxy for each device.
- adb for every device, with `input` and `uiautomator` in every app.
- One MCP server for all devices.

Good to know before you start:

- It is Android 11 without Google services, camera, Bluetooth and 32-bit libraries. Many banking apps and games with strong protection do not start.
- 3D games may crash. [Roblox does on a Radeon Vega 8](https://github.com/MaxUaLLM/manydroid/issues/2), and that is not fixed yet.
- The tests drive devices through the manager and its page. A device in a window of its own has not been tested on Windows.
- The programs are not signed, so Windows may ask before it runs them the first time.

Based on [Tinydroid](https://github.com/zhinea/tinydroid) 0.11.5. Free for noncommercial use, see `LICENSE` and `NOTICE` in the archive. `openjdk-classes-src.tar.gz` is the source code of the OpenJDK classes in the Android image; you do not need it to run anything.
