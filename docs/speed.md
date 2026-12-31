# Speed

How fast HeldBy is, and what it costs while it runs. Measured on 2027-01-01 with HeldBy 0.1.0 on a Mac with an M5, 16 GB and macOS 26.5.2, with about 800 processes and a Docker with 3 containers. Windows and Linux were not measured.

## Measure it

```sh
pnpm tauri signer generate --ci -w "$TMPDIR/budget.key"
KEY=$(cat "$TMPDIR/budget.key.pub")
CI=true pnpm tauri build --bundles app,dmg --config scripts/budget.json --config "{\"plugins\":{\"updater\":{\"pubkey\":\"$KEY\"}}}"
node scripts/budget.mjs
node scripts/budget.mjs --long
```

The first run takes about three minutes, `--long` about seven. Both end with an error when a limit is not kept. The key is only there so that HeldBy looks for new versions, as a real one does. Throw it away afterwards.

The measured app is a release build with one more part, `src-tauri/src/budget.rs`, which no release has. That part does nothing without `HELDBY_BUDGET=1`. It prints when things happen, types one port into the field, and presses Enter there. Stopping is then the work of HeldBy itself, with every check.

**It is made so that you can go on working,** and that changes some numbers:

- Its windows are fully transparent and take no clicks. "Drawn" is when the page has made the picture. The screen shows it up to one frame later, and that is not measured.
- It never takes the keyboard, but its pages are told that they have it. So everything moves as it does in use.
- WebKit is told not to look whether other windows cover it. So the CPU is that of a window in full view.
- No sound and no shortcut. The icon goes away as soon as it is there.

## What is counted

- **CPU** is the share of one core, over 20 seconds, of HeldBy, its web pages and the commands it runs, such as `docker`. The work inside of Docker is not in it. Without the focus it is a whole minute.
- **Memory** is what the Activity Monitor shows, for HeldBy and its web pages together.
- **The small screen** opens because HeldBy is started once more. The time from the click is without that second start, as a click on the icon or the shortcut has none.
- The slowest of ten has to keep the limit, not only the middle one.
- The map and the bar draw the programs that run on the computer. With more memory in use there is more to draw, so only runs right after each other can be compared.

## The first numbers

Three runs, before anything was changed. Middle and slowest are the range over the runs.

| | Middle of 10 | Slowest of 10 | Limit |
| --- | --- | --- | --- |
| Start, until the icon is there | 171 to 174 ms | 180 to 198 ms | |
| Small screen, from the click until drawn | 71 to 86 ms | 96 to 117 ms | 150 ms |
| The same by starting HeldBy again | 118 to 137 ms | 137 to 163 ms | |
| Typing, until the list has changed | 18 to 26 ms | 35 to 36 ms | 100 ms |
| Enter, until the port is free | 63 to 67 ms | 70 to 105 ms | |
| Big window, until drawn | 34 to 35 ms | 64 to 73 ms | |
| One look at about 770 processes | 32 to 39 ms | 42 to 49 ms | |

| | Three runs | Limit |
| --- | --- | --- |
| CPU, all closed | 0.25, 0.25, 0.25 % | 0.5 % |
| CPU, small screen open | 28, 36, 34 % | |
| CPU, big window in use | 74, 71, 71 % | |
| CPU, big window without the focus | **4.8, 4.9, 4.8 %** | 1.5 % |
| Memory, all closed | 340, 380, 380 MB | |
| Memory, big window open | 364, 348, 471 MB | |
| Memory, both opened once, then 50 times | **176 to 246, 172 to 206 MB** (two runs) | 10 % more |
| Memory, big window open for 5 minutes | 286, 289 MB (two runs) | |
| The .dmg | 7.11 MB | |
| The app on the disk | 15.53 MB | |
| JavaScript, packed | 119 KB | |
| Fonts, packed | 203 KB | |

In bold: over the limit.
