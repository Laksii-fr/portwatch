# PortWatch

See what is running on your ports, and close it with a click.

## Install

Download `PortWatch_x.y.z_x64-setup.exe` from the
[latest release](https://github.com/Laksii-fr/portwatch/releases/latest) and run it.
It needs 64-bit Windows 10 or 11, and doesn't need administrator rights.

The installer isn't code-signed yet, so Windows SmartScreen may warn you.
Choose **More info**, then **Run anyway**.

## What it does

- Lists every listening TCP port with the program behind it, refreshed every 2 seconds.
- Recognises dev servers such as Next.js, Vite, Django and Flask, and shows the project folder.
- Closes a dev server and everything it started with one click. Other apps ask for a second click.
- Never closes Windows itself, Docker or WSL.

Closing is immediate, like ending a task in Task Manager. Programs that run as a
Windows service, such as PostgreSQL, may need PortWatch to be run as administrator.

## Develop

Needs [Node.js](https://nodejs.org) and [Rust](https://rustup.rs) with the MSVC build tools.

```
npm install
npm run dev     # run the app
npm test        # run the tests
npm run build   # build the setup exe into src-tauri/target/release/bundle/nsis
```

The interface is in `ui/`, and the port scanning and closing is in `src-tauri/src/`.

## Release

Set the version in `package.json`, commit, then push a matching tag:

```
git tag v0.1.0
git push origin v0.1.0
```

GitHub Actions builds the setup exe and attaches it to a new release.
