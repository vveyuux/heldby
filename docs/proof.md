# Proof

What was tried before building on it. "Not tried yet" means nobody has seen it work.

## 1. Reading ports and processes

2026-12-31, HeldBy 0.1.0.

All tests passed on macOS, Windows and Ubuntu 22.04 in the CI run of commit 94ae7d6. The ones in `src-tauri/tests/scan.rs` start small Node.js servers and look for them:

| Seen | macOS | Windows | Ubuntu 22.04 |
| --- | --- | --- | --- |
| A server on IPv4 and IPv6 with two ports is one row | yes | yes | yes |
| Folder, command and environment can be read without admin rights, also with spaces and Thai in the folder | yes | yes | yes |
| An empty argument does not let the environment into the command | yes | yes | yes |
| Two processes that share a port are one row | yes | yes, only the one that opened the port is named | yes |
| Threads are not taken for processes | yes | yes | yes |
| A program that is only connected to a port does not hold it | yes | yes | yes |
| A port is taken while a server listens and free after it | yes | yes | yes |
| A program that wrote a new name over its command shows no environment | yes | not tested | yes |
| A finished process that its parent did not collect is not there | yes | not tested | yes |
| A server is still found after its folder was deleted | yes | not tested | yes |

- One look takes about 15 ms on a Mac with about 690 processes, in a release build.
- On a Mac, ports held by programs of other users are seen as taken. Since 2027-01-01 they have the name that `netstat` gives them: seen on macOS 26.5.2 with a VPN and with Remote Login. A Mac before macOS 15 may give no names: not tried.

## 2. Small screen

2026-12-31, HeldBy 0.1.0.

Seen on macOS, by starting the built app and reading its windows:

- Every start by hand opens the big window, once: the first one ever, a later one, starting it again while it runs, and opening the app again as a double click does. Seen on 2027-01-01 in the lines that the silent build of [speed.md](speed.md) prints, not yet by hand.
- `--small` opens the small screen of a HeldBy that runs, and closes it when it is open. This is the command for Wayland: not tried there.
- Starting it again while the big window is minimized: not tried yet.
- `--hidden` opens nothing, also on a first start.

Seen on macOS, in a build with extra logging:

- The small screen gets the keyboard while the other app stays in front. In one run the page had the focus 5 ms after opening began, with the cursor already in the field.
- A system alert takes the focus: the small screen stays open. When the alert is gone, the page has the focus again within 0.1 seconds. Losing the focus after that closes it as usual. This was seen before HeldBy also counted alerts on another Space, so it has to be seen again by hand.
- Another app comes to the front while the alert still waits: the small screen closes within 0.3 seconds and stays closed when the alert ends.
- Hidden together with the whole app, as Cmd+H does, it opens again on the next start with the keyboard ready. The keys Cmd+H themselves: not tried.
- Hidden while the alert is up, it stays hidden after the alert.

Found on the way: `show_and_make_key` of `tauri-nspanel` gives the keys to the view around the page, which drops them. HeldBy gives them to the page itself.

### By hand

Start with the app not running. Typed digits show under the field, and after closing they move to "Before".

| Try | macOS | Windows | Linux X11 | Linux Wayland |
| --- | --- | --- | --- | --- |
| Click the icon and type `3000` at once, 10 times: "Before" shows `3000` ten times | not tried yet | not tried yet | not tried yet | not tried yet |
| Click the icon again: it closes and does not come back | not tried yet | not tried yet | not tried yet | not tried yet |
| Hold the button on the icon longer than 200 ms: it closes and does not come back | acts on press | acts on press | not tried yet | not tried yet |
| Esc closes it | not tried yet | not tried yet | not tried yet | not tried yet |
| A click outside closes it | not tried yet | not tried yet | not tried yet | not tried yet |
| It opens over another app in full screen | not tried yet | not tried yet | not tried yet | not tried yet |
| Ctrl+Alt+P (Ctrl+Option+P on a Mac) opens it | not tried yet | not tried yet | not tried yet | not tried yet |
| Right click on the icon: it opens the small screen, on Linux a menu where Open and Quit work | opens, closes, and the icon does not stay lit: with clicks sent to the icon, not by hand | not tried yet | not tried yet | not tried yet |
| The icon is easy to see on a light and on a dark bar | not tried yet | not tried yet | not tried yet | not tried yet |
| A real folder permission prompt: answer it, then type and press Esc | not tried yet | - | - | - |
| Leave the prompt open and click another app: the small screen closes | not tried yet | - | - | - |
| Control + click on the icon opens the small screen | the same | - | - | - |
| Cmd+H, then open it again | not tried yet | - | - | - |

On Windows and Ubuntu 22.04 the unit tests passed and the installers were built, in the CI run of commit 94ae7d6. Nobody has opened the screen there yet.

### Big window

2027-01-01, macOS 26.5.2, in a release build with extra logging: when the window is zoomed and back, the page has a new width in every picture on the way, 19 of them in 0.35 seconds. Before, it kept the old one until the window stood still. The double click on the top of the window that asks for this: not tried in the built app.

2027-01-02: without the focus the map stands still after 6 seconds, and Mission Control then showed a still picture. HeldBy now looks for the windows that the Dock lays over every screen while Mission Control is open. Seen by hand on macOS 26.5.2: the map moves there.

## 3. Start again

2026-12-31, HeldBy 0.1.0.

Seen on macOS 26.5 with throwaway projects. A test program outside of HeldBy opened each one, stopped it with the rules of HeldBy, started it with `rerun::start`, and did both a second time. Once in a temporary folder and once in a folder in Documents.

"Back" means: the first port was held again by the program that was just opened, within the 10 seconds that HeldBy waits, and the page answered with status 200.

| Project | Opened with | Temporary folder | Documents |
| --- | --- | --- | --- |
| Next.js 16.5.3 | `next dev --port N` | back, 2 of 2 | back, 2 of 2 |
| Next.js 16.5.3 | `npm run dev -- --port N` | back, 2 of 2 | back, 2 of 2 |
| Next.js 16.5.3 | `pnpm dev --port N` | back, 2 of 2 | back, 2 of 2 |
| Vite 8.4.6 | `vite --port N` | back, 2 of 2 | back, 2 of 2 |
| Vite 8.4.6 | `npm run dev -- --port N` | back, 2 of 2 | back, 2 of 2 |
| Vite 8.4.6 | `pnpm dev --port N` | back, 2 of 2 | back, 2 of 2 |
| .NET 8 | `dotnet watch run --urls http://localhost:N` | back, 2 of 2 | back, 2 of 2 |
| Python 3.9 | `python3 -m http.server N` | back, 2 of 2 | back, 2 of 2 |
| Python 3.9 | `python3 app.py N` | back, 2 of 2 | back, 2 of 2 |
| Python 3.9 | `uvicorn main:app --reload --port N` from a `.venv` | back, 2 of 2 | back, 2 of 2 |
| Next.js with Tailwind CSS | `npm run dev`, which is `run-p` of `next dev` and `tailwindcss --watch` | back, 2 of 2 | back, 2 of 2 |
| Node.js | a server that connects to the router once when it starts | back, 2 of 2 | back, 2 of 2 |

- The port was held again after 0.2 to 0.9 seconds, `dotnet watch` took 2.4 to 3.7 seconds.
- After every restart Tailwind still built the CSS when a page changed.
- Vite, Python and Node.js had the same environment as before. With .NET three values were new, all of them made by `dotnet watch` for each run. Next.js writes a title over its command, so its environment could not be compared.
- `dotnet watch` did not close when it was asked, and was forced after 3 seconds. The compiler that .NET keeps for all projects was left running, on purpose.
- The connection to the router worked before and after.
- An app without a window, opened by the system with `open`, came back on its port 2 of 2 times.

Not tried yet: a restart from HeldBy itself. macOS may then ask whether HeldBy can use Documents or the local network. The test program ran from a terminal, so this says nothing about those questions.

On Windows and Ubuntu 22.04 the same start was only tried by the tests, with small Node.js servers, directly and through npm. They passed in the CI run of commit 94ae7d6: 17 on Ubuntu and on macOS, 13 on Windows. The other 4 do not run on Windows: three about closing or cleaning up after a start, one about a command that stays whole the second time.

## 4. Cartridge scene

2026-12-31, HeldBy 0.1.0.

Seen on macOS 26.5 with an Apple M5, in the window of a release build with extra code that opened the big window and counted. The card was 653×196, the program in it was running, and the display showed 60 frames per second. Two runs:

| Theme | Pixels drawn | Measured | Mean | Longest wait between two frames |
| --- | --- | --- | --- | --- |
| Light | 1306×392, as on a Retina display | 5.0 seconds | 60 frames per second | 18 ms, which is 55 per second |
| Dark | 980×294, as on a display without Retina | 4.6 seconds, then the window lost the focus | 60 frames per second | 18 ms, which is 55 per second |

- No frame was dropped, and the scene never had to lower its resolution.
- CPU while it drew the light theme at 1306×392: 4% for HeldBy, 4% for the page and 6% for the graphics process of WebKit, of one core.
- After the window lost the focus nothing was drawn any more. Over 8 seconds the page used 0.1% and all other processes 0.0%. Another window covered it at that time.

Not tried yet in the app: the dark theme at 1306×392, and the CPU while the window is still in sight but another one has the focus.

Seen in headless browsers, Chromium and WebKit. The clock was set by hand and the focus was simulated: the page was only told that it had lost it or got it back.

- Without the focus nothing is drawn, also when the page is in sight. A program that stops or starts then is drawn once, in its new state, and does not flicker when the focus comes back.
- With reduced motion every change is drawn once, in its last state.
- A lost graphics context comes back with the same picture.
- Without WebGL2, or when the shader does not compile, there is no scene and nothing is left in the card.

Found on the way: the build replaced `light-dark()` in the CSS with something that only follows the system, so a theme chosen by hand did nothing. `cssTarget` in `vite.config.ts` stops that.

Windows and Linux: not tried yet.

## 5. Stop with real runners

2026-12-31, HeldBy 0.1.0.

Each runner opened a small `web` and `api` in a throwaway project. `web` was stopped with the stop of HeldBy (`src-tauri/tests/tools.rs`), first without a yes and then, when HeldBy warned, with one. Before the yes nothing had closed, in every run. 4 seconds later the test looked at what was gone. On macOS the server ended by the signal. On Ubuntu most runners were tried three times: the server ended by the signal, with code 0 and with code 143. `run-p` with flags was tried with the first two. The ones with `microfrontends.json`, with a flag for the script and with `overmind -r` were tried only with the signal.

"Warns" means: HeldBy named the port of `api` before it stopped anything.

macOS 26.5:

| Runner | HeldBy | `api` |
| --- | --- | --- |
| turbo 2.11.19 `turbo dev`, plain and with its own screen (`--ui=tui`) | warns | closed |
| turbo 2.11.19 `turbo dev --continue` | stops at once | kept running |
| turbo 2.11.19 `turbo dev -- --continue`, where the flag goes to the script | warns | closed |
| turbo 2.11.19 `turbo dev` where a third app runs `docker run` | warns, also about `docker` | closed, the container too |
| concurrently 10.1.0 | stops at once | kept running |
| concurrently 10.1.0 `-k` | warns | closed |
| concurrently 10.1.0 `--restart-tries 2` | stops at once, then says that concurrently opened it again | kept running |

Ubuntu 22.04 (arm64, in a container):

| Runner | HeldBy | `api` |
| --- | --- | --- |
| turbo 1.13.4, 2.0.14, 2.11.19 `turbo dev`; 2.11.19 also `turbo watch dev`, `--ui=tui`, `--continue=never` | warns | closed |
| turbo 2.11.19 `--continue`, `--continue=dependencies-successful` | stops at once | kept running |
| turbo 2.11.19 `turbo dev -- --continue`, where the flag goes to the script | warns | closed |
| turbo 2.11.19 with `microfrontends.json` | warns, also about the port of the proxy | closed, the proxy too |
| concurrently 10.1.0 | stops at once | kept running |
| concurrently 10.1.0 `--restart-tries 2` | stops at once, then says that concurrently opened it again | kept running |
| concurrently 7.6.0 `--kill-others`; 10.1.0 `-k`, `--kill-others-on-fail` | warns | closed |
| nx 17.3.2, 20.8.4, 24.2.1 `nx run-many -t dev` with the scripts of `package.json`, also with `--nxBail` | stops at once | kept running |
| nx 24.2.1 `nx run-many` where one task has two commands (`nx:run-commands`) | warns | closed, but not after code 0 |
| nx 24.2.1 `nx run-many` where each task has one command (`nx:run-commands`) | warns for nothing: it looks like the line above | kept running |
| npm-run-all2 9.1.0 `run-p`, under npm, pnpm 12.31.0 and yarn 1.22.22 | warns | closed |
| npm-run-all 4.1.5 `run-p` | warns | closed under yarn, kept running under npm and pnpm |
| both with `-c`, before or after the names of the scripts | stops at once | kept running |
| both with `-r` | warns | closed |
| both with `-c` and `-r` | warns | closed under 4.1.5, kept running under 9.1.0 |
| foreman 0.90, honcho 2.0.0, hivemind 1.1.0 | warns | closed |
| overmind 2.5.1 | warns | closed |
| overmind 2.5.1 `--any-can-die` | warns for nothing: only overmind itself knows the flag | kept running |
| overmind 2.5.1 `-r web` | warns for nothing. `web` is opened again, and HeldBy does not say by whom | kept running |
| goreman 0.3.19 | warns for nothing | kept running |
| goreman 0.3.19 `-exit-on-error`, or `exit_on_error` in `.goreman` | warns | closed, but not after code 0 |
| process-compose 1.130.0 | warns for nothing | kept running |
| process-compose 1.130.0 with `restart: exit_on_failure` | warns | closed, but not after code 0 |
| process-compose 1.130.0 with `restart: always` | warns for nothing, then says that it was opened again | kept running |
| Task 3.40.0 | warns | closed, but not after code 0 |
| Task 3.55.0 | warns for nothing | kept running |
| Task 3.55.0 with `--failfast` or `failfast: true` | warns | closed, but not after code 0 |
| mise 2026.12.23 `mise run` | warns | closed, but not after code 0 |
| mise 2026.12.23 `mise run -c dev` | stops at once | kept running |
| mise 2026.12.23 `mise run dev -c`, where the flag goes to the task | warns | closed |
| moon 2.6.10 `moon run` | warns | closed, but not after code 0 |
| pnpm 12.31.0 `pnpm -r --parallel dev` | warns | closed, but not after code 0 |
| pnpm 12.31.0 `pnpm -r --parallel --no-bail dev` | stops at once | kept running |
| pnpm 12.31.0 `pnpm -r --parallel dev --no-bail`, where the flag goes to the script | warns | closed |
| lerna 10.1.3 `lerna run dev --parallel` | warns for nothing | kept running |

- Nothing closed without a warning in any of these runs, after the changes below.
- HeldBy still warns for nothing where a file of the project or the version of the tool decides and the command does not show it. A warning too many costs one more click, a missing one costs a running program.
- With one server under it, none of the runners led to a warning, except goreman, which holds a port of its own (8555) and closes with its last server.

Changed because of this:

- pnpm 11 and 12 open a small shell of their own beside every script. HeldBy took it for work of the user: each stop of a plain `pnpm dev` warned that `dash` would close too, and "Start again" would have left pnpm out. Seen fixed on Ubuntu with pnpm 10, 11 and 12, and on a Mac with pnpm 12.14 in a project with one script: no warning, and all of it closed in 69 ms.
- moon and overmind closed `api` without a warning.
- `nx run-many`, `run-p -c`, `mise run -c` and `pnpm --no-bail` were warned about for nothing. So was nx 20 with only one server. A flag counts only where the runner reads it itself.
- On Ubuntu a server that concurrently opened again (`--restart-tries`) came back without a reason. Now HeldBy names concurrently there too. A shell with a loop that opens its server again is named itself, and not the program above it.
- `tsx watch` outside of a project stayed when its server was stopped, and would have opened it again after the next change of a file.

Watchers and servers that open others, on the same Ubuntu. HeldBy stopped all of it at once, without a warning, and nothing was left or came back:

| Tool | The server it opens |
| --- | --- |
| nodemon 3.1.15, `node --watch` (22.24), `tsx watch` 4.23.18, uvicorn 0.54.0 `--reload` | the same command each time |
| air 1.69.0, also with its proxy, which is in the row of the server | the same command each time |
| cargo-watch 8.5.3 `-x run` | the same command each time |
| nodemon with `go run .` (Go 1.27.5) | another path each time: `/tmp/go-build<number>/b001/exe/shop`, or a folder of the Go cache when the code was built before |
| netlify-cli 27.33.0 `netlify dev` | one row with its own ports, stopped from the port of the inner server and from its own |
| wrangler 4.177.0 `wrangler dev` | one row, `workerd` holds ports of its own |
| Vite 7.3.8 and 8.4.6 with `@cloudflare/vite-plugin` 1.72.4 and 2.2.3 | one row, `workerd` holds ports of its own |
| Nuxt 3.21.11 `nuxi dev` | one row, no other program holds a port |
| Gatsby 5.16.4 `gatsby develop` | one row, only its child holds the port |

- nodemon, `node --watch`, `tsx watch`, air and cargo-watch were also tried with a server that does not hear SIGTERM. Everything was gone after 3 seconds at the latest. No watcher opened the server again.
- A server that takes 1.5 seconds to close got that time under npm and under pnpm 10, 11 and 12.
- After a change of a file nodemon did not end the server of `go run`. The old one stayed on the port, with nothing above it, and each new one gave up because the port was taken. HeldBy was not tried in that state.
- None of these watchers ignores SIGTERM. One that does, outside of a project, would open its server again after each stop, and HeldBy would not say why.

Not tried:

- On Windows: none of these tools. The stop itself ran there with small Node.js servers, in the CI run of commit 1aead47: 23 tests in `src-tauri/tests/stop.rs` and 3 in `src-tauri/tests/watch.rs`. On macOS: only turbo, concurrently and pnpm.
- A real service that the system keeps running, and whether the command that HeldBy shows for it works. Homebrew ran no service on the Mac, and nothing was installed or started for this.
- cargo-tauri, forego, `dotnet watch`, watchexec, Vercel, and `turbo dev` with a container on Ubuntu.
- The same from the screen of HeldBy. The test called the functions behind it.

## 6. Updating itself

2027-01-01, macOS 26.5.2. Two throwaway builds of HeldBy, 0.0.1 and 0.0.2, with their own identifier and a throwaway key, and a server on the same Mac in the place of GitHub. The page of 0.0.1 asked for the update by itself, as the button **Update** does.

| The file | What happened |
| --- | --- |
| Signed with another key | downloaded and refused: it says that the key is another one. 0.0.1 stayed and went on running |
| Signed with the right key | 0.0.2 took its place and opened by itself about a second later. One HeldBy was running, not two |

HeldBy asked only for `latest.json` and the file, with `tauri-plugin-updater/2.14.1` as its name and nothing about HeldBy or its version.

Not tried yet: a real release from GitHub, an app in Applications that macOS keeps from being changed, and Windows and Linux.

## 7. Other tools for containers

On 2027-01-02, macOS 26.5.2 on an M5, each from a temporary folder and deleted afterwards. `src-tauri/tests/docker.rs` ran against each one: it lists, stops, forces and starts real containers.

| | Tests | Holds the port |
| --- | --- | --- |
| OrbStack, Docker 29.10.2 | 7 of 7 | `OrbStack` |
| Colima 0.10.3, Docker 29.5.2 | 7 of 7, once 6: a new container was not in the first look | `ssh` |
| Rancher Desktop 1.25.0 with `dockerd` 29.9.2 | 7 of 7 | `limactl` |
| Podman 6.2.1, through the `docker` command | 6 of 7: it does not ask a paused container to close, only forcing works | `gvproxy` |

Not read by HeldBy, only looked at:

- `nerdctl` in Colima: one row called Docker, which cannot be stopped.
- `container` 1.8.0 of Apple: a row called `container-runtime-linux` for each container. Stopping it turns off its virtual machine at once, so HeldBy warns first. Its own list then says `stopped`, and it could be started again.

Found by it: `podman ps` leaves out paused containers, so HeldBy now asks for them.

### Kubernetes

On the same day, in a Colima of its own, with real clusters. All of it was deleted afterwards.

| | In HeldBy | Stopped and started again |
| --- | --- | --- |
| kind 0.33.0 | `try-control-plane`, with a warning | Docker had to force it, as it does not close by itself, not even in 90 seconds. The node was ready again and its deployment ran. |
| k3d 5.9.0 | `k3d-try2-serverlb`, with a warning: only this one has ports | both nodes ready again |
| minikube 1.39.0 | `minikube`, with a warning | the container runs, the cluster does not. `minikube start` brought it back in 10 seconds. |
| The k3s in Colima | one row called Docker, with the ports of its services | cannot be stopped |
| `kubectl port-forward`, two of them | `svc/web` and `deployment/web` | only looked at |

Docker Desktop, OrbStack and Rancher Desktop have a Kubernetes too, which was not tried. Their ports are held by the same programs as above, which HeldBy never stops.
