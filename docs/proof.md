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
- On a Mac, ports held by programs of other users are seen as taken, but without a name.

## 2. Small screen

2026-12-31, HeldBy 0.1.0.

Seen on macOS, by starting the built app and reading its windows:

- The first start opens the small screen, writes `settings.json` and keeps running. A later start opens nothing.
- Starting the app again closes the small screen when it is open and opens it when it is closed.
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
| Right click on the icon: Open and Quit work | not tried yet | not tried yet | not tried yet | not tried yet |
| The icon is easy to see on a light and on a dark bar | not tried yet | not tried yet | not tried yet | not tried yet |
| A real folder permission prompt: answer it, then type and press Esc | not tried yet | - | - | - |
| Leave the prompt open and click another app: the small screen closes | not tried yet | - | - | - |
| Control + click on the icon shows only the menu | not tried yet | - | - | - |
| Cmd+H, then open it again | not tried yet | - | - | - |

On Windows and Ubuntu 22.04 the unit tests passed and the installers were built, in the CI run of commit 94ae7d6. Nobody has opened the screen there yet.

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
