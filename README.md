<div align="center">

<img src="icon.svg" alt="" width="128">

# HeldBy

[![Latest version](https://img.shields.io/github/v/release/vveyuux/heldby?label=version&labelColor=2b2c29&color=c8551b)](https://github.com/vveyuux/heldby/releases/latest)
[![For macOS, Windows and Linux](https://img.shields.io/badge/for-macOS_%C2%B7_Windows_%C2%B7_Linux-55555c?labelColor=2b2c29)](#download)
[![MIT license](https://img.shields.io/badge/license-MIT-55555c?labelColor=2b2c29)](LICENSE)

**Port 3000 is already in use. But by what?**

**HeldBy shows which program holds a port, stops only that one, and can start it again.**<br>Type the number, see what has it, and press Enter to stop it.

[**Download**](#download) · [Use it](#use-it) · [What it does](#what-it-does) · [Questions](#questions) · [How it works](#how-it-works)

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="docs/small-dark.webp">
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/small-light.webp">
  <source media="(prefers-color-scheme: dark)" srcset="docs/stop-dark.webp">
  <img src="docs/stop-light.webp" alt="The small screen of HeldBy. 3000 is typed, it says that shop-web holds this port, and the button says Stop 3000. After Enter, the row says stopped, and the memory comes back" width="376">
</picture>

</div>

**Is it safe to try?** HeldBy looks once more right before it stops anything. If another program has the port by then, nothing is stopped. If other servers would close too, it says which ones and waits for your answer. It needs no password to see your ports, and it changes nothing in your projects. There is no account and there are no statistics. [What goes to the internet](#what-goes-to-the-internet)

## Download

### [Get the latest version](https://github.com/vveyuux/heldby/releases/latest)

Open **Assets** on that page and take the file for your computer.

| | Your computer | File that ends in |
|---|---|---|
| **macOS** 14.5 or newer | Apple silicon and Intel | `_universal.dmg` |
| **Windows** 10 or newer | 64-bit (x64) | `_x64-setup.exe` |
| **Ubuntu** 22.04, **Debian** 12 or newer | 64-bit (x64) | `_amd64.deb` |
| **Fedora** | 64-bit (x64) | `.x86_64.rpm` |
| **Other Linux** | 64-bit (x64) | `_amd64.AppImage` |

HeldBy is new. Its tests run on all three systems, but nobody has used it by hand on Windows or Linux yet, and on a Mac only parts of it were tried. [What was tried](docs/proof.md)

### The first time you open it

HeldBy has no paid certificate from Apple or Microsoft, so your computer may warn you.

**macOS**

1. Open the `.dmg`, drag HeldBy to **Applications** and open it from there.
2. macOS says that it can't check the app. Press **Done**, not *Move to Trash*.
3. Open **System Settings → Privacy & Security**, scroll down to **Security** and press **Open Anyway**. The button is there for about an hour after step 2.
4. The warning comes once more. This time press **Open**. Your Mac may ask for your password.

**Windows**

1. Open the installer. A window says *Windows protected your PC*.
2. Press **More info**, then **Run anyway**.

If Smart App Control is on in Windows 11, it can block the installer without such a button.

**AppImage**

Make it runnable first: `chmod +x HeldBy_*.AppImage`

**New versions**

HeldBy tells you when there is a new version, and installs it when you press **Update**.

## Use it

1. **Open the small screen.** Click the icon of HeldBy in the menu bar of a Mac, or in the tray on Windows and Linux. On a Mac and on Windows, both mouse buttons do that. `Ctrl+Alt+P` opens it from any app, which is `⌃⌥P` on a Mac. When you start HeldBy yourself, the big window opens instead, which is the way when your Linux has no tray.
2. **Type a port**, such as `3000`. You see which program holds it, or **Free**.
3. **Press Enter** to stop that program.
4. **Need it again?** It stays there, but pale. Its switch starts it again, until you quit HeldBy.

You can paste an address such as `localhost:3000` too. If more than one program fits, Enter stops nothing until you choose one with the arrow keys.

## What it does

### See what your ports are for

The button at the bottom right of the small screen opens the big window. It has every server, database and container that waits at a port, under the project it belongs to, and containers without one are under Docker. The thicker the band, the more memory the program takes. Other apps stand below as small cartridges, and parts of the system at the end of them. Point at one to see what it is. Click it, and it gets a row and a band too, until you click it again.

The other two buttons at the bottom of the small screen look for a new version and quit HeldBy. On Linux the menu of its icon has them too.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/window-dark.webp">
  <img src="docs/window-light.webp" alt="The big window. On a black screen, bands go from the memory of your work to three projects, and from there to seven ports, each with a switch. Below are a tray with apps, the chosen program with a big Stop button, and the ones that are older than a day">
</picture>

</div>

Click a row or a cartridge to see its folder, its command and how long it has been running. Press the number, the folder or the command to copy it. From there you can also open it in the browser or copy its link. A project has the name of its folder, and a click on that name gives it another one, only in HeldBy.

### Stop only that one

One command such as `npm run dev` often runs several programs. HeldBy stops them together. The terminal and the editor you started it from stay open, and so does a browser that has the page open.

HeldBy asks before it goes on when:

- other programs would close too. Small helpers from the same command, such as Tailwind, close without a question. HeldBy names them afterwards.
- the system would start the program again, for example with `brew services`. Then you get the command that really ends it.
- a container would delete itself, or a virtual machine would turn off
- a container is a part of a Kubernetes cluster
- an app on Linux may have work that isn't saved

The switch beside the name of a project stops all of it, and starts it again later. Programs with such a warning stay on until you have read it.

### Start it again

The switch runs the same command in the same folder, with the same environment. A container is started again as it was, and a Mac app with a window opens as from the Dock. If another program has the port by now, HeldBy says which one and starts nothing.

When HeldBy could not read all it needs, the row has a button that copies the command instead.

### Find what you left on

**Older than a day** lists the dev servers that have been on for more than a day, and how much memory you get back. One switch stops them, except those with a warning.

### Docker

Each container with a port on this computer is a row of its own. Only that container is stopped. Docker and the other containers go on.

HeldBy asks the `docker` command, so it also works with **OrbStack**, **Colima**, **Rancher Desktop** (with `dockerd`) and **Podman** when that command speaks to them. It shows the containers of one of them at a time. All of them stand under **Docker**. Podman without the `docker` command, `nerdctl` and the `container` command of Apple are not read: you see a program that holds the port, but not the container.

A container of **kind**, **k3d** or **minikube** is a part of a Kubernetes cluster, so HeldBy warns you before it stops one. The switch brings a cluster of kind or k3d back. For minikube you also have to run `minikube start`. A Kubernetes that is built into Docker Desktop or a tool like it cannot be stopped from here. Each `kubectl port-forward` is a row with the name of what it leads to, such as `svc/api`.

### Search and shortcuts

In the big window, press **Ctrl or Cmd with K**. Type `3000` and press Enter to go to that row, or `stop 3000` and Enter to stop it. The name of a project or a program finds it too. You can choose another shortcut for the small screen in **Settings**.

Wayland on Linux gives no shortcuts to apps. **Settings** then shows a command that you can add to the keyboard settings of your computer.

### Make it yours

Light or dark, six colors, nine app icons, in English or Thai. You can turn off the sounds, and let HeldBy open with the computer. All of it is in **Settings**.

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/look-dark.webp">
  <img src="docs/look-light.webp" alt="The Appearance window with nine app icons, six colors and the theme" width="502">
</picture>

</div>

## Questions

<details>
<summary><b>Why can't I stop some of them?</b></summary>
<br>

They are not yours to stop, or too much would stop with them: a part of the system, a program of another user, or Docker itself. A program in WSL has to be stopped in WSL. The row says why.

On a Mac, ports 5000 and 7000 can belong to AirPlay. To free them, turn off **AirPlay Receiver** in System Settings.

</details>

<details>
<summary><b>It says Free, but my server can't use the port. Why?</b></summary>
<br>

Windows keeps some ports for itself, for example for Hyper-V and WSL, and HeldBy can't see those. Choose another number. This shows which ones Windows keeps:

```sh
netsh interface ipv4 show excludedportrange protocol=tcp
```

</details>

<details>
<summary><b>Why does macOS ask for my Documents folder?</b></summary>
<br>

A project of yours is probably in it. HeldBy reads a folder there for .NET programs, to find the name of the project. A server that you start again from HeldBy reads its own files there. If you say no, you can still see and stop programs, but such a server may not run.

</details>

<details>
<summary><b>What happens when I quit HeldBy?</b></summary>
<br>

What runs keeps running. What you stopped can no longer be started from HeldBy. If you would lose the switch of a stopped program, the button that quits asks you first. Quit in the Dock of a Mac does not ask.

If your Linux has no tray, open the big window, press **Ctrl with K** and choose **Quit HeldBy**.

</details>

<details>
<summary><b>Which ports are not in the list?</b></summary>
<br>

Ports for UDP, and programs that are only connected to a port. If your system doesn't say who holds a port, you only see that it is in use. A Mac also gives the names of programs of other users.

</details>

<details>
<summary><b>How do I remove it?</b></summary>
<br>

Turn off **Open with the computer** if you turned it on, quit HeldBy, then remove it like any other app. You can also delete [the folders with all it keeps](#what-it-keeps).

</details>

## How it works

- **Who holds a port:** the system tells which of your programs waits at each TCP port. HeldBy then reads how that program was started, in which folder, when, and how much memory it takes. It looks every 2 seconds while one of its screens is open. While you use another app, the big window only looks for ports that came or went, every 6 seconds for those of the system, and reads the rest once a minute.
- **Which project:** HeldBy goes up from the folder the program runs in, to the one with `.git` in it, or else to the nearest one with a file such as `package.json`.
- **Stopping:** the program is asked to close. A dev server such as Vite or Next.js gets 3 seconds and is then forced. Any other program gets 10 seconds, and is only forced when you press **Force close**. What isn't saved is lost then. Windows can only ask a program that has a window. There a dev server is forced at once, and for any other program without a window you get **Force close** right away.
- **After a stop,** HeldBy looks for 2 more seconds. If another program opened it again, the row says which one.
- **Docker:** HeldBy uses the `docker` command on your computer, and only for the Docker that runs there. Docker asks a container to close, and forces it when that takes too long. A database gets 10 seconds, and is only forced when you press **Force close**.
- **Starting again:** passwords and keys in the environment of a program stay in memory. HeldBy never writes them to a file and never shows them. When HeldBy quits, they are gone.
- **Output:** what a program prints after HeldBy started it again goes to a file, such as `rerun-3000.log`. HeldBy empties it when it gets larger than 5 MB, and when HeldBy quits. While HeldBy is closed, nobody watches the size.
- **Updates:** HeldBy only installs a file that is signed with its own key for that version.

### What goes to the internet

Only the question if there is a new version. HeldBy asks GitHub when it starts and then every hour, and when you press **Check for updates**. There is no switch to turn this off.

GitHub sees the internet address of your computer, as every website does. The question has the name and version of the updater inside HeldBy in it, but not your programs or your version of HeldBy. When you press **Update**, HeldBy asks once more and downloads the new version from GitHub. From the file it asks for, GitHub can tell which system you have.

The programs that you start again can use the internet, as they did before.

### What it keeps

Your settings, the names you gave to projects and the icon you chose are files on your computer:

| | Settings | Output of programs | Kept by its windows |
|---|---|---|---|
| **macOS** | `~/Library/Application Support/app.heldby.desktop` | `~/Library/Caches/app.heldby.desktop` | `~/Library/WebKit/app.heldby.desktop` |
| **Windows** | `%APPDATA%\app.heldby.desktop` | `%LOCALAPPDATA%\app.heldby.desktop` | the same as the output |
| **Linux** | `~/.config/app.heldby.desktop` | `~/.cache/app.heldby.desktop` | `~/.local/share/app.heldby.desktop` |

The second folder also has a small file that remembers which programs still write there. The windows keep the color of each project. The paths of your project folders are in there too, and in the file with the names.

**How it works** in the settings of HeldBy says more about each of these.

## Develop

Needs Node 22, pnpm, Rust and the [Tauri system packages](https://tauri.app/start/prerequisites/).

```sh
pnpm install
pnpm tauri dev
```

Before a pull request, run `pnpm check`, `pnpm test`, `pnpm build` and then `cargo test` in `src-tauri`. On a Mac with the command line tools of Xcode, `pnpm screens` opens both screens in both themes and both languages, with a mock in the place of Rust, and checks what is in them. `pnpm screens board` runs only the checks of the big window.

When a package was added or has another version, run `node scripts/notices.mjs`, which collects the licenses for **Credits**. `pnpm test` tells when that is needed.

## Credits

The icons of programs come from [Simple Icons](https://simpleicons.org) (CC0), [Lobe Icons](https://github.com/lobehub/lobe-icons) (MIT), [Devicon](https://github.com/devicons/devicon) (MIT) and [SVG Logos](https://github.com/gilbarbara/logos) (CC0). Some have a license of their own, which is in the app under **Settings → Credits**.

The names and logos are trademarks of their owners. HeldBy is not affiliated with them or endorsed by them. [Which icons are left out, and why](docs/brands.md)

The fonts are [Geist](https://github.com/vercel/geist-font) and [Anuphan](https://github.com/cadsondemak/Anuphan) (OFL).

HeldBy is made with [Tauri](https://tauri.app), [Svelte](https://svelte.dev) and more than 300 other packages. Their licenses are in the app too, under **Settings → Credits**.

## License

[MIT](LICENSE)
