# Speed

How fast HeldBy is, and what it costs while it runs. Measured on 2027-01-01 with HeldBy 0.1.0 on a Mac with an M5, 16 GB and macOS 26.5.2, with about 800 processes and a Docker with 3 containers. Windows and Linux were not measured.

## Measure it

```sh
CI=true pnpm tauri build --bundles app,dmg --config scripts/budget.json
node scripts/budget.mjs
node scripts/budget.mjs --long
```

The first run takes about three minutes, `--long` about seven. Both end with an error when a limit is not kept.

This build lies where a normal one does, in `src-tauri/target/release/bundle`. Build HeldBy again before you use what is there: this one has no shortcut and keeps its settings elsewhere.

The measured app is a release build with one more part, `src-tauri/src/budget.rs`, which no release has. That part does nothing without `HELDBY_BUDGET=1`. It prints when things happen, types one port into the field, and presses Enter there. Stopping is then the work of HeldBy itself, with every check.

**It is made so that you can go on working,** and that changes some numbers:

- Its windows are fully transparent and take no clicks. "Drawn" is when the page has made the picture. The screen shows it up to one frame later, and that is not measured.
- It never takes the keyboard, but its pages are told that they have it. So everything moves as it does in use.
- WebKit is told not to look whether other windows cover it. So the CPU is that of a window in full view.
- No sound and no shortcut. The icon goes away as soon as it is there.

## What is counted

- **CPU** is the share of one core, over 20 seconds, of HeldBy, its web pages and the commands it runs, such as `docker`. The work inside of Docker is not in it. Without the focus it is a whole minute.
- **Memory** is what the Activity Monitor shows, for HeldBy and its web pages together.
- **The small screen** opens because HeldBy is started once more with `--small`. The time from the click is without that second start, as a click on the icon or the shortcut has none.
- The slowest of ten has to keep the limit, not only the middle one.
- The map and the bar draw the programs that run on the computer. With more memory in use there is more to draw, so only runs right after each other can be compared.

## Before and after

Both versions in turns, two full runs of the old one and three of the new one. Where one number stands, the runs differ by less than what is shown.

| | Limit | Before | After |
| --- | --- | --- | --- |
| CPU, big window without the focus | 1.5 % | **4.9 to 5.0 %** | 1.2 to 1.3 % |
| CPU, big window in use | | 74 to 77 % | 56 to 57 %, later 45 % |
| CPU, small screen open (three times in turns) | | 35 to 36 % | 21 % |
| CPU, all closed | 0.5 % | 0.25 to 0.35 % | 0.25 to 0.30 % |
| Memory, both opened 50 times, against once | 10 % more | **+40, +20 %** | +2, +8, **+16 %** |
| Memory, big window open for 5 minutes | | 286, 289 MB | 274, 273, 267 MB |
| Small screen, from the click, middle and slowest | 150 ms | 79 to 85, 128 ms | 63 to 84, 135 ms |
| Typing, middle and slowest | 100 ms | 18 to 34, 36 ms | 16 to 19, 36 ms |
| Enter, until the port is free | | 65 to 67 ms | 66 to 67 ms |
| Big window, until drawn | | 34 ms | 35 ms |
| Start, until the icon is there | | 167 to 170 ms | 171 to 172 ms, once 869 ms |
| One look at about 820 processes | | 36 to 38 ms | 36 ms |
| The .dmg | | 7.11 MB | 7.12 MB |

"Later" is one full run on the same day, after the map had stopped to draw what is out of sight. All limits were kept in it, with 1.42 % without the focus. Other programs were running then, so the numbers can only roughly be compared.

**With the look of a player,** later on the same day, one full run: 1.15 % without the focus, 34 % with the big window in use, 14 % with the small screen open. The bands use less of the map, as apps have no band any more, and the bar of the small screen leaves them out too. The small screen took 82 ms from the click, the slowest 109, and typing 18 and 33 ms. The .dmg is 7.18 MB.

**With a look for Mission Control,** 2027-01-02, one full run: 1.38 % without the focus. Four times a second HeldBy then asks the system which windows are on the screen, which takes 0.25 ms. In use 33 %, the small screen 78 ms from the click.

**With a band for the app that is chosen,** later that day, one full run: 1.49 % without the focus, right under the limit, and 36 % in use. The run chooses no app by itself, so what that band costs is not measured. The small screen took 12 ms from the click, the slowest 29, and typing 13 and 16 ms. With the group for Docker, three more runs of that part alone: 1.25, 1.26 and 1.28 % without the focus. Close Mission Control before you measure: the map moves while it is open, and then it was 32 %.

**Right before 0.1.0,** the same day, one full run with all of what is below: 1.43 % without the focus, 28 % in use, 35 % with the pointer on the map, 17 % with the small screen open and 0.35 % with all closed. The small screen took 13 ms from the click, the slowest 32, and typing 13 and 16 ms. All limits were kept.

In bold: over the limit. All rows below the memory did not change: they differ less than two runs of the same version. The memory right after a window was opened or closed says little: in the old version alone it was between 221 and 471 MB from run to run, mostly by what the graphics part of WebKit held at that moment.

**The memory after 50 openings is not always within its limit.** It was not seen to grow on and on, but that was only tried in the first version and with the small screen alone: 136 MB after 1 opening, 169 after 50, 165 after 150 and 160 after 300. The big window was not opened more than 50 times. WebKit seems to clean up in its own time, so the number depends on when that was, and one failed run alone says little.

## What was changed

1. **A big window that nobody uses reads less.** It still looks every 2 seconds for ports that came or went, and every 6 for those of the system and of other users, as `netstat` takes 10 of the 20 ms. All the rest, such as memory and Docker, is read once a minute, and at once when the window gets the focus. For 13 seconds after a stop, a start or a port that changed, all of it is read as before. A row that is older than 3 seconds is read again before it is stopped, and so is a container when its list is older than in a window that is in use. If the row turns out to be another one, nothing is stopped.
2. **The map draws only what is in sight.** CPU in use from 75 to 58 %. Its canvas stays in place while the rows scroll, and both move in the same picture. When the browser still scrolled the canvas, the bar on the left jumped by up to 28 points in 11 to 18 of 150 pictures of the screen, and now in none.
3. **The small screen draws its empty ticks once for each look at the ports,** not for every picture, and copies them in between. CPU from 36 to 30 %.
4. **The small screen makes 30 pictures a second while only its light goes up and down,** and 60 as soon as anything moves. CPU from 25 to 21 %, in turns with the version before it.
5. **Docker is asked once where it is, not twice.** One command less every 10 seconds, about 0.15 % of CPU.
6. **The big window makes 30 pictures a second while its ticks only flow and its cartridge only glows.** Both leave out the same ones. It is 60 again as soon as the pointer moves, something scrolls, or a row comes, goes or changes. It stays 60 as long as the pointer is on the map: at first it went to 30 whenever the pointer rested there for 0.2 seconds, and that could be felt as a stutter. The CPU in use below is without a pointer on the map. CPU in use from 43.0 and 43.8 to 28.3 and 28.5 %, in turns with the version before it, 12 seconds each. Most of that is the graphics part of WebKit, from 24 to 12 %.
7. **The bars of the map are kept as a picture,** and made again when one of them moves, changes its colour or gets dim, when the map scrolls, and after every look at the ports. Before, their glow was worked out 30 times a second. CPU in use from 24.7 to 22.5 %, in one build that changed between both ways, 8 seconds each. No value of a colour differs by more than 3 of 255 from before, in both themes and at one and two pixels for a point.
8. **A big window that nobody uses asks `netstat` every third time.** Without the focus from 1.41 and 1.45 to 1.15 and 1.32 %, in turns, a minute each. One full run just before it had 1.58 %, over the limit, and the version before number 7 was no lighter: 1.44 and 1.45 %. With more processes and ports than the days before, each look costs more.

## What was tried and taken back

| Tried | Why it went |
| --- | --- |
| Sending the ports as text and not as a script | the memory after 50 openings was not smaller |
| Sending nothing when nothing is new | the same |
| Keeping the rows that did not change | neither memory nor CPU changed |
| Emptying the canvas when a screen closes | the memory did not change |
| One buffer for the commands of all processes | 2 ms less in a loop, nothing in the running app |
| Leaving out the bars of the map that are out of sight | smaller than the difference between two runs |
| Giving the picture of the bars back when the window closes | the memory was the same, 150 to 183 MB with all closed after 20 openings, also without that picture |
| Sleeping with a timer over the pictures that are left out | worse: 33 and not 27 to 28 % with the big window, and 1 % less at most with the small screen |

What is left, in the same build with one part switched off at a time: of 24.7 % with the big window in use, the ticks are 6, the cartridge 4 and the pale ground of the bands 1.5. Of 15.6 % with the small screen open, the ticks are 2.3 and the empty ones 0.5 to 1.4. The rest is there as long as anything moves at all.

One look at the ports takes 20 ms when nothing else runs, and nearly all of that is the system: 13 for the processes, 3 for who holds which port and 3 for `netstat`. To make the rows takes 0.3 ms. `sysinfo` reads the command of every process once more than HeldBy needs, which is 3 to 4 ms of it. It cannot be told not to, and reading the processes without it is not worth the risk in an app that stops them.

Looked at, and left as it is: the 5.7 MB of icons take 12 ms to read, once and beside the start. The fonts that no language of HeldBy needs are about 70 KB of a 15 MB app.
