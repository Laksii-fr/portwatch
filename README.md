<div align="center">
  <img src="src-tauri/icons/128x128.png" width="72" alt="">
  <h1>PortWatch</h1>
  <p><b>See what's running on your ports. Stop it with a click.</b></p>
  <p>
    <a href="https://github.com/Laksii-fr/portwatch/releases/latest"><b>Download for Windows</b></a>
    &nbsp;·&nbsp; <a href="#what-you-can-do">What you can do</a>
    &nbsp;·&nbsp; <a href="#build-it-yourself">Build it yourself</a>
  </p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/portwatch-dark.png">
    <img src="docs/portwatch-light.png" width="540" alt="PortWatch listing three dev servers, with their ports, project names, frameworks and running time, above two databases">
  </picture>
</div>

`Port 3000 is already in use.` By what? Usually a server you forgot about, in a
terminal you closed an hour ago. PortWatch shows you which project it is and stops it,
so you don't have to run `netstat`, copy a PID and run `taskkill`.

## What you can do

### Stop a server with one click

Press the square. PortWatch stops the server and everything it started, then checks
that the port is free.

<img src="docs/stop.gif" width="540" alt="Clicking the stop button next to online-store. The row disappears and a message says port 3000 is free.">

### Find out what's on a port

Type a port number, a project name or an app. Databases and other apps ask for a second
click, so you won't stop one by accident.

<img src="docs/find.gif" width="540" alt="Typing 5432 to find PostgreSQL, then clicking stop twice to confirm.">

### And also

- **Open a server in your browser** with the arrow next to it.
- **Spot forgotten servers** by how long they've been running.
- **See the details** by hovering over a row: folder, full command, PID and start time.
- **Use light or dark**, whichever Windows is set to.

## Install

1. Download `PortWatch_x.y.z_x64-setup.exe` from the [latest release](https://github.com/Laksii-fr/portwatch/releases/latest).
2. Run it. You don't need administrator rights.

Works on 64-bit Windows 10 and 11.

> [!NOTE]
> The installer isn't code-signed yet, so Windows SmartScreen may warn you.
> Choose **More info**, then **Run anyway**.

## What it recognises

| Type | Recognised by name |
|---|---|
| **JavaScript** | Next.js, Nuxt, Astro, Remix, React Router, Vite, Angular, Create React App, Gatsby, Expo, React Native, NestJS, Storybook, webpack, Parcel, Wrangler, Node.js, Bun, Deno |
| **Python** | Django, Flask, FastAPI, Uvicorn, Streamlit, Jupyter |
| **Other languages** | Rails, Laravel, Spring Boot, Ruby, PHP, Java, .NET, Go, Rust, Hugo |
| **Databases and services** | PostgreSQL, MySQL, MariaDB, MongoDB, Redis, SQL Server, nginx, Apache, Ollama |

Anything else that's listening still shows up, under **Other apps**.

## Good to know

- **Stopping is immediate**, like ending a task in Task Manager. The program gets no chance to save.
- **Windows, Docker and WSL are locked.** Stopping them here could take down far more than one port. Stop containers from Docker instead.
- **Some databases run as Windows services.** To stop those, run PortWatch as administrator.
- **It lists TCP ports only**, and refreshes every 2 seconds.

## Build it yourself

You need [Node.js](https://nodejs.org) and [Rust](https://rustup.rs) with the MSVC build tools.

```sh
npm install
npm run dev      # run the app
npm test         # run the tests
npm run build    # build the setup exe
```

The setup exe ends up in `src-tauri/target/release/bundle/nsis`. PortWatch is built with
[Tauri](https://tauri.app): the interface is in [`ui/`](ui), and the code that finds and stops
servers is in [`src-tauri/src/`](src-tauri/src).

<details>
<summary>Publishing a release</summary>

Set the version in `package.json`, commit, then push a matching tag:

```sh
git tag v0.1.1
git push origin v0.1.1
```

GitHub Actions builds the setup exe and attaches it to a new release.

</details>
