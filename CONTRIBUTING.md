# Contributing

The most useful thing to send is something that breaks: what you did, what should have happened, and the log of the device (`manydroid log NAME`). Look through the log first, it can contain what the app wrote about you. No APKs of commercial apps, please.

Two parts of this repository have different homes:

- `manager/`, the page, the command line and the MCP server, is from here. So are several devices at once, automation of every app, and proxies with a password.
- The rest is [Tinydroid](https://github.com/zhinea/tinydroid). If an app fails in Tinydroid itself as well, the repair belongs there, where everybody gets it. Try that before you report it to them.

## Changing something

[docs/manager.md](docs/manager.md#building) says how to build, [docs/architecture.md](docs/architecture.md) how it works inside, [docs/testing.md](docs/testing.md) how it is tested. Before a pull request:

    python3 tests/lang.py
    cargo test --profile quick -p manydroid -p tinydroid -p tinydroid-core
    PROFILE=quick tools/package.sh out && python3 tests/many.py out/manydroid-linux-x86_64 app.apk

Write like the code around it: dense Rust, few helpers, comments that say why. Say what you tried and what you did not. "Not tried on Windows" is a good sentence.

## Not wanted here

Ways around the protection of games and other apps, a device that claims to be a certified phone, tools for registering accounts in bulk, and Google's own packages.

## Translating

The page has its texts in `manager/src/page.html`, English and Russian side by side. For the device itself, copy [lang/id.txt](lang/id.txt), name the copy after the language and put your words into the second line of each pair.

What you contribute, you give under the [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0), as in Tinydroid. It is passed on under [the license of this project](LICENSE).
