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
- It stays open when a system alert takes the focus. After the alert closes it does not get the focus back by itself.

Found on the way: `show_and_make_key` of `tauri-nspanel` gives the keys to the view around the page, which drops them. HeldBy gives them to the page itself.

### By hand

Start with the app not running. Typed digits show under the field, and after closing they move to "Before".

| Try | macOS | Windows | Linux X11 | Linux Wayland |
| --- | --- | --- | --- | --- |
| Click the icon and type `3000` at once, 10 times: "Before" shows `3000` ten times | not tried yet | not tried yet | not tried yet | not tried yet |
| Click the icon again: it closes and does not come back | not tried yet | not tried yet | not tried yet | not tried yet |
| Esc closes it | not tried yet | not tried yet | not tried yet | not tried yet |
| A click outside closes it | not tried yet | not tried yet | not tried yet | not tried yet |
| It opens over another app in full screen | not tried yet | not tried yet | not tried yet | not tried yet |
| Ctrl+Alt+P (Ctrl+Option+P on a Mac) opens it | not tried yet | not tried yet | not tried yet | not tried yet |
| Right click on the icon: Open and Quit work | not tried yet | not tried yet | not tried yet | not tried yet |
| The icon is easy to see on a light and on a dark bar | not tried yet | not tried yet | not tried yet | not tried yet |

On Linux and Windows only this was run: the unit tests on Ubuntu 22.04, and a compile check of the Windows code.
