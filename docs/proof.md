# Proof

What was tried before building on it. "Not tried yet" means nobody has seen it work.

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

On Linux and Windows only this was run: the unit tests on Ubuntu 22.04, and a compile check of the Windows code.
