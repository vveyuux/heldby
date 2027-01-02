import type { Language } from './i18n.svelte.ts'

/** `code` between backticks, and [what stands on the screen] between brackets. {config}, {logs} and {pages} are folders, see Help.svelte.
 * `group` is the heading above the first topic of a group. */
export type Topic = { id: string; group?: string; name: string; text: string[] }

/** Only what the code does now. `pnpm test` compares the two languages, the labels and the numbers. */
export const help: Record<Language, Topic[]> = {
  en: [
    {
      id: 'start',
      group: 'Getting started',
      name: 'Start here',
      text: [
        'Type the number of the port you need. HeldBy shows which program holds it, and Enter stops that one.',
        'HeldBy lives in the menu bar of a Mac, and in the tray on Windows and Linux. A click on its icon opens the small screen, where you type. The button at the bottom right of it opens the big window, which shows how much memory each program takes. That window also opens whenever you start HeldBy yourself, which is the way when your Linux has no tray. The first time it has the opening screen, and the house at the top brings that back. When HeldBy opens with the computer, it stays closed.',
        'A stopped program stays in the list, but pale. Its switch starts it again, as long as HeldBy runs.',
        '[Older than a day] counts the dev servers that you may have forgotten, and the big window lists them. One switch stops them, except those with a warning that you have to read first.',
      ],
    },
    {
      id: 'owner',
      name: 'How it knows who holds a port',
      text: [
        'It asks your computer, without a password. The system tells which of your programs waits at each port. For a program of another user, it may only say that the port is in use.',
        'HeldBy then reads how that program was started, in which folder, how long ago and how much memory it takes. The folder says which project it is.',
        'It looks again every 2 seconds, as long as one of its screens is open. While you use another app, the big window only looks for ports that came or went, every 6 seconds for those of the system, and reads the rest once a minute.',
        'Only programs that wait at a port are listed, not those that are just connected to one. Ports for UDP are not in the list.',
      ],
    },
    {
      id: 'memory',
      name: 'What the thickness means',
      text: [
        'The thicker the band in the big window, the more memory the program takes. A stopped one has no band. Click a band or its row to choose the program, and click again to let go of it.',
        'The number in a row counts the program and what HeldBy stops together with it. So it is about what you get back.',
        '[Your work uses] is the sum of your projects and of what stands under [Docker] and [No project], not all the memory in use. What stands under [Apps] has a sum of its own there. Docker tells the memory of its containers a moment later than all else, and until then their bands are pale.',
        '`+1` beside a name means that the same program holds one more port. Point at it to see which.',
      ],
    },
    {
      id: 'names',
      name: 'Names of projects',
      text: [
        'A project has the name of its folder. Click the name in the big window to give it another one.',
        'Only HeldBy shows that name, and nothing in the project changes. [Use the folder name] brings the old one back.',
        'To find the project, HeldBy goes up from the folder that the program runs in. It takes the folder with `.git` in it, or else the nearest one with a file such as `package.json`. A container without a project is under [Docker], and a database or a dev server without one is under [No project].',
        'Other apps are small cartridges under [Apps], and what belongs to the system is at the end of them. Point at one to see its port and its name, and click it to choose it, then press Stop. Another click lets go of it. In the big window it then has a row and a band too, and an app of several programs can be opened there, to stop just one. A gray one is stopped, and has a button that starts it again. One that has something to tell you gets a row as well. A search finds all of them.',
      ],
    },
    {
      id: 'keys',
      name: 'Search and shortcuts',
      text: [
        'A shortcut opens the small screen from any app. At first it is `Ctrl+Alt+P`, which is `⌃⌥P` on a Mac. You can choose another one in [Settings].',
        'You have to hold two keys and press a third. One of the two is Ctrl, or ⌘ on a Mac and Win on Windows. With fewer keys, typing or copying in other apps would stop working.',
        "Linux with Wayland gives no shortcuts to apps. [Settings] then shows a command. Add a shortcut that runs it in your computer's own keyboard settings.",
        'The small screen takes only the number of a port. You can paste an address such as `localhost:3000` too. If more than one program fits, Enter stops nothing until you choose one with the arrow keys.',
        'In the big window, press Ctrl or ⌘ with K. `3000` goes to that row, `stop 3000` stops it, and the name of a project or a program finds it too. What it finds stands under the name of its project.',
      ],
    },
    {
      id: 'stop',
      group: 'Stopping',
      name: 'How it stops only that one',
      text: [
        'HeldBy stops the program that holds the port, and what belongs to it. A browser that has the page open is not touched.',
        'It looks once more right before it stops anything. If another program has the port by then, nothing is stopped, and HeldBy tells you so.',
        'One command such as `npm run dev` often runs several programs. HeldBy stops them together. The terminal and the editor you started it from stay open.',
        'If other programs would close too, HeldBy names them first and waits for your answer. Only small helpers from the same command, such as Tailwind, are named afterwards.',
        'The switch beside the name of a project in the big window stops all of it. When all of it is stopped, the same switch starts it again.',
      ],
    },
    {
      id: 'force',
      name: 'Stop anyway, or force close',
      text: [
        '[Stop anyway] means: I have read the warning, stop it. [Force close] means: do not wait, end it now.',
        '[Stop anyway] comes before anything is stopped, when others would close too, something may be lost, or it would come right back. After it, the program is asked to close, as usual. HeldBy does not save your work, so do that before you press.',
        '[Force close] comes when a program was asked and still runs after 10 seconds, or when it cannot be asked at all. It ends at once, and what is not saved is lost.',
        'Dev servers such as Vite or Next.js are the exception. They get 3 seconds and are then forced without a question. On Windows they are forced at once, as it has no way to ask them.',
      ],
    },
    {
      id: 'docker',
      name: 'Docker',
      text: [
        'Each container is a row of its own, and only that container is stopped. Docker itself and the others go on.',
        'Docker asks the container to close, and forces it when that takes too long. A database gets 10 seconds from HeldBy, and is only forced when you press [Force close].',
        'The switch starts the same container again. One that was started with `--rm` deletes itself when it stops, so HeldBy warns you first and cannot bring it back.',
        'Only containers with a port on this computer are listed. The rest of the list also works when Docker is off.',
        'OrbStack, Colima, Rancher Desktop and Podman work too, when the `docker` command on your computer speaks to them. HeldBy shows the containers of one of them at a time.',
        'A container of kind, k3d or minikube is a part of a Kubernetes cluster, so HeldBy warns you first. The switch brings kind and k3d back, and minikube also needs `minikube start`. Each `kubectl port-forward` has the name of what it leads to, such as `svc/api`.',
      ],
    },
    {
      id: 'locked',
      name: "Why some can't be stopped",
      text: [
        'Because they are not yours to stop, or because too much would stop with them. Such a program has no switch, and HeldBy says why.',
        'It can be a part of the system, a program of another user, or Docker itself, which would take all containers with it. A program in WSL has to be stopped in WSL.',
        'A Mac can use ports 5000 and 7000 to receive AirPlay. If you need them, turn off AirPlay Receiver in System Settings.',
        'A row can also be several programs of one app. Open it, and stop just one.',
      ],
    },
    {
      id: 'back',
      name: 'Why some come back',
      text: [
        'Because something else starts them again. On a Mac that is often `brew services`, and on Linux systemd.',
        'HeldBy checks this before it stops such a program, and shows the command that really ends it, for example `brew services stop redis`. Press [Copy command] and run it in a terminal. With [Stop anyway] it stops, but most likely comes back.',
        'After each stop HeldBy looks for 2 more seconds. If another program opened it again, the row says which one. When that one can be stopped too, there is a button for it.',
      ],
    },
    {
      id: 'again',
      group: 'Starting again',
      name: 'Start again, and your secrets',
      text: [
        'HeldBy runs the same command in the same folder, with the same environment. Passwords and keys in that environment stay in memory only.',
        'The environment is the list of settings that a program gets when it starts. HeldBy never writes it to a file and never shows it. When HeldBy quits, the list is gone, and so are the stopped rows.',
        'A Mac app with a window is different. macOS opens it, as if you had clicked it in the Dock.',
        'If another program has the port by now, HeldBy says which one and starts nothing.',
        'If one command had opened several programs, the switch may bring back only this one. The row then says so, and has the command for all of them when HeldBy knows it.',
        'Some rows have a button that copies the command instead of a switch. HeldBy could not read all it needs, so run that one in a terminal.',
      ],
    },
    {
      id: 'log',
      name: 'Where its output goes',
      text: [
        'Into a file. What a program prints after HeldBy started it again is no longer in the old terminal.',
        'For port 3000 the file is `{logs}rerun-3000.log`. If a start fails, HeldBy shows you the first error from it.',
        'HeldBy empties the file when it gets larger than 5 MB, and when HeldBy quits.',
        'While HeldBy is closed, nobody watches the size. A program that goes on running and prints a lot can fill the disk. Stop it before you quit, or open HeldBy again: it then empties a file that is too large.',
      ],
    },
    {
      id: 'quit',
      name: 'When you quit HeldBy',
      text: [
        'What runs keeps running, also what HeldBy started again. What you stopped can no longer be started from here.',
        'Closing the window does not quit. HeldBy stays in the menu bar or the tray, and you quit with the button in the small screen or from the menu of that icon. Without a tray, press Ctrl or ⌘ with K in the big window and choose [Quit HeldBy]. If you would lose stopped programs that still have a switch, it asks you first. Rows that only have a command to copy go without a question.',
        'Quit in the Dock of a Mac does not ask, and neither does shutting down. The stopped rows are then lost. Start what you still need before that.',
      ],
    },
    {
      id: 'free',
      group: 'Your computer',
      name: 'Free, but it does not work',
      text: [
        '[Free] means that no program waits at that port. On Windows that is not always enough.',
        'Windows keeps some ports for itself, for example for Hyper-V and WSL. They are not in the list that HeldBy reads, so it may call them free.',
        'If your server is not allowed to use such a port, choose another number. To see which ones Windows keeps, run `netsh interface ipv4 show excludedportrange protocol=tcp`.',
      ],
    },
    {
      id: 'folders',
      name: 'What macOS asks you',
      text: [
        'macOS may ask if HeldBy can read your Documents, Desktop or Downloads. That can happen when a project is in one of them.',
        'HeldBy reads a folder there for .NET programs, to find the name of the project file. A server that you start again from HeldBy reads its own files there, and macOS may ask for that in the name of HeldBy.',
        'If you say no, you can still see and stop programs as before. But a server that you start again there may not run, as it cannot read its files.',
        'macOS can also ask about devices on your network, when a server that you started again talks to one. You can change your answers in System Settings, under Privacy & Security.',
      ],
    },
    {
      id: 'files',
      name: 'What HeldBy keeps',
      text: [
        'Your settings, the names you gave to projects and the icon you chose. They are files on this computer.',
        'They are in `{config}`: `settings.json`, `names.json`, `icon.png` and `tray.png`. `names.json` also has the paths of those projects. If you delete these files while HeldBy is closed, it starts with the settings and names it had at first.',
        '[Open with the computer] is kept by the system. The windows of the app keep the colors of projects in `{pages}`, with the path of each project. What HeldBy started again has a file for its output, and one small file remembers which programs still write to theirs.',
      ],
    },
    {
      id: 'net',
      name: 'What goes to the internet',
      text: [
        'Only the question if there is a new version. HeldBy asks GitHub when it starts and then every hour, and when you press [Check for updates].',
        'The question is the address of one small file, and the name and version of the updater in HeldBy, `tauri-plugin-updater`. GitHub also sees the internet address of your computer, as every website does. Your version of HeldBy, your system and your programs are not in it.',
        'When you press [Update], HeldBy asks once more, and downloads the new version from GitHub. From the file it asks for, GitHub can tell your system.',
        'HeldBy sends no statistics and has no account. All icons are inside the app, and it only speaks to the Docker on this computer. [Open] goes to `http://localhost`, which is this computer too.',
        'The programs that you start again can use the internet, as they did before.',
      ],
    },
    {
      id: 'update',
      name: 'New versions',
      text: [
        "When there is a new version, both screens say so, and so does the menu of the icon. Nothing is installed until you press [Update]. [Later] puts it away until the next version, or until HeldBy starts again. Until then you find it in [What's new] and in that menu.",
        "HeldBy then downloads the file and checks who signed it. It installs only what is signed with HeldBy's own key, for that version. After that it closes, and the new one opens by itself. Your computer may ask for a password first, if the app is in a protected place.",
        'What runs keeps running, also what HeldBy started again. If it is still stopping something, it waits for that first. While it installs, nothing else can be stopped. What you stopped can no longer be started from here. If you would lose stopped programs that still have a switch, it asks you first. Rows that only have a command to copy go without a question.',
        'If it does not work, HeldBy says why, and you can press [Update] again. On Windows an installer does the last step, after HeldBy has closed. If something goes wrong there, the installer says it.',
        "The number at the top of the big window is your version. A click on it opens [What's new]. A dot beside it means that the version is new here and you have not looked yet.",
      ],
    },
  ],
  th: [
    {
      id: 'start',
      group: 'เริ่มต้น',
      name: 'เริ่มตรงนี้',
      text: [
        'พิมพ์เลข port ที่อยากใช้ HeldBy จะบอกว่าโปรแกรมไหนใช้อยู่ กด Enter แล้วตัวนั้นก็หยุด',
        'HeldBy อยู่บนแถบเมนูของ Mac ส่วน Windows กับ Linux อยู่ใน tray คลิกที่ icon แล้วจอเล็กจะเปิดขึ้นมาให้พิมพ์ ปุ่มมุมขวาล่างของจอเล็กจะเปิดหน้าต่างใหญ่ ซึ่งเห็นด้วยว่าแต่ละตัวกิน RAM เท่าไร เวลาคุณเปิด HeldBy เอง หน้าต่างใหญ่ก็จะขึ้นมาเลย ถ้า Linux ของคุณไม่มี tray ให้ใช้วิธีนี้ ครั้งแรกสุดจะมีหน้าแรกขึ้นก่อน อยากดูอีกให้กดปุ่มรูปบ้านด้านบน ส่วนตอนที่มันเปิดพร้อมเครื่อง หน้าต่างใหญ่จะไม่ขึ้น',
        'ตัวที่หยุดแล้วยังอยู่ในรายการแบบจางๆ เปิดสวิตช์แล้วมันจะรันใหม่ ทำได้จนกว่าจะออกจาก HeldBy',
        '[เปิดค้างเกินหนึ่งวัน] นับ dev server ที่คุณอาจลืมปิดไว้ ในหน้าต่างใหญ่จะเห็นด้วยว่ามีตัวไหนบ้าง สวิตช์เดียวหยุดได้หมด ยกเว้นตัวที่มีคำเตือนให้อ่านก่อน',
      ],
    },
    {
      id: 'owner',
      name: 'รู้ได้ยังไงว่าใครใช้ port',
      text: [
        'ถามจากเครื่องของคุณเอง ไม่ต้องใส่รหัสผ่าน ระบบจะบอกว่าโปรแกรมไหนของคุณเปิด port ไหน แต่ถ้าเป็นของ user อื่น อาจบอกแค่ว่า port นั้นไม่ว่าง',
        'จากนั้น HeldBy จะอ่านว่าโปรแกรมนั้นเปิดด้วยคำสั่งอะไร ใน folder ไหน เปิดมานานแค่ไหน และกิน RAM เท่าไร ดูจาก folder ก็รู้ว่าเป็นของโปรเจกต์ไหน',
        'ถ้าเปิดจอของ HeldBy อยู่ แอปจะอ่านใหม่ทุก 2 วินาที แต่ตอนที่คุณใช้แอปอื่นอยู่ หน้าต่างใหญ่จะดูแค่ว่ามี port ไหนเปิดหรือปิดไป ถ้าเป็น port ของระบบจะดูทุก 6 วินาที ส่วนที่เหลืออ่านนาทีละครั้ง',
        'ในรายการมีเฉพาะโปรแกรมที่เปิด port รออยู่ ตัวที่แค่ต่อเข้าไปหาจะไม่ขึ้น และไม่รวม port แบบ UDP',
      ],
    },
    {
      id: 'memory',
      name: 'แถบหนาหรือบาง บอกอะไร',
      text: [
        'แถบในหน้าต่างใหญ่ยิ่งหนา โปรแกรมนั้นยิ่งกิน RAM มาก ตัวที่หยุดแล้วจะไม่มีแถบ คลิกที่แถบหรือที่แถวเพื่อเลือก คลิกซ้ำคือเลิกเลือก',
        'เลขในแต่ละแถวนับโปรแกรมนั้นรวมกับตัวที่ HeldBy จะหยุดไปพร้อมกัน เลยพอบอกได้ว่าหยุดแล้วจะได้ RAM คืนเท่าไร',
        '[งานของคุณใช้] คือผลรวมของโปรเจกต์คุณ รวมกับตัวที่อยู่ใต้ [Docker] และ [ไม่อยู่ในโปรเจกต์] ไม่ใช่ RAM ทั้งหมดที่เครื่องใช้ ส่วนตัวที่อยู่ใต้ [แอป] มียอดรวมแยกไว้ตรงนั้น Docker บอก RAM ของ container ช้ากว่าตัวอื่นนิดหน่อย ระหว่างรอแถบจะเป็นสีจาง',
        '`+1` ข้างชื่อ แปลว่าโปรแกรมเดียวกันใช้ port อื่นอยู่อีกหนึ่ง port ชี้ที่ตรงนั้นก็เห็นว่าเป็นเลขอะไร',
      ],
    },
    {
      id: 'names',
      name: 'ชื่อโปรเจกต์',
      text: [
        'โปรเจกต์ใช้ชื่อเดียวกับ folder ถ้าอยากเปลี่ยน คลิกที่ชื่อในหน้าต่างใหญ่ได้เลย',
        'ชื่อใหม่เห็นแค่ใน HeldBy ไม่แตะอะไรในโปรเจกต์ กด [ใช้ชื่อ folder] เมื่ออยากได้ชื่อเดิมคืน',
        'HeldBy หาโปรเจกต์โดยไล่ขึ้นไปจาก folder ที่โปรแกรมรันอยู่ เจอ folder ที่มี `.git` ก็ใช้อันนั้น ถ้าไม่มีก็ใช้อันที่ใกล้ที่สุดที่มีไฟล์อย่าง `package.json` ส่วน container ที่ไม่มีโปรเจกต์จะอยู่ใต้ [Docker] และ database หรือ dev server ที่ไม่มีโปรเจกต์จะอยู่ใต้ [ไม่อยู่ในโปรเจกต์]',
        'แอปอื่นๆ เป็นตลับเล็กๆ อยู่ใต้ [แอป] ของระบบอยู่ท้ายสุด ชี้แล้วเห็นเลข port กับชื่อ คลิกเพื่อเลือก แล้วค่อยกดหยุด คลิกซ้ำคือเลิกเลือก ในหน้าต่างใหญ่ตัวที่เลือกจะมีแถวกับเส้นขึ้นมาด้วย ถ้าเป็นแอปที่มีหลายโปรแกรมก็กางดูแล้วหยุดแค่ตัวเดียวได้ ตลับสีเทาคือตัวที่หยุดแล้ว และมีปุ่มให้เปิดกลับ ตัวไหนมีเรื่องต้องบอกจะมีแถวขึ้นมาด้วย และค้นหาได้ทุกตัว',
      ],
    },
    {
      id: 'keys',
      name: 'ค้นหาและคีย์ลัด',
      text: [
        'อยู่ในแอปไหนก็กดคีย์ลัดเปิดจอเล็กได้ ตอนแรกตั้งไว้เป็น `Ctrl+Alt+P` ถ้าเป็น Mac คือ `⌃⌥P` เปลี่ยนได้ใน [ตั้งค่า]',
        'คีย์ลัดต้องกดค้างสองปุ่มแล้วกดอีกปุ่ม หนึ่งในสองปุ่มที่ค้างต้องเป็น Ctrl หรือ ⌘ บน Mac หรือ Win บน Windows ถ้าใช้น้อยกว่านี้จะไปทับการพิมพ์หรือ copy ในแอปอื่น',
        'Linux ที่ใช้ Wayland ไม่ให้แอปตั้งคีย์ลัดเอง ใน [ตั้งค่า] จะมีคำสั่งให้แทน เอาไปเพิ่มเป็นคีย์ลัดในตั้งค่าคีย์บอร์ดของเครื่อง',
        'จอเล็กรับแค่เลข port จะวาง address อย่าง `localhost:3000` ก็ได้ ถ้าตรงกันหลายตัว กด Enter แล้วจะยังไม่หยุดอะไร ต้องกดลูกศรเลือกก่อน',
        'ในหน้าต่างใหญ่ กด Ctrl หรือ ⌘ กับ K พิมพ์ `3000` เพื่อไปที่แถวนั้น หรือ `หยุด 3000` เพื่อหยุดตัวนั้น ค้นด้วยชื่อโปรเจกต์หรือชื่อโปรแกรมก็ได้ ผลที่เจอจะแยกไว้ใต้ชื่อโปรเจกต์',
      ],
    },
    {
      id: 'stop',
      group: 'หยุดโปรแกรม',
      name: 'หยุดยังไงไม่ให้โดนตัวอื่น',
      text: [
        'HeldBy หยุดแค่โปรแกรมที่ถือ port นั้น กับตัวที่เป็นส่วนหนึ่งของมัน browser ที่เปิดหน้าเว็บนั้นค้างไว้ไม่โดนไปด้วย',
        'ก่อนหยุดจะเช็คอีกรอบ ถ้าตอนนั้น port เปลี่ยนไปเป็นของโปรแกรมอื่นแล้ว HeldBy จะไม่หยุดอะไรเลย และจะบอกให้รู้',
        'คำสั่งเดียวอย่าง `npm run dev` มักเปิดหลายโปรแกรมพร้อมกัน HeldBy จะหยุดให้ทั้งชุด ส่วน terminal กับ editor ที่คุณใช้เปิดมันยังอยู่เหมือนเดิม',
        'ถ้าหยุดแล้วโปรแกรมอื่นจะดับตาม HeldBy จะบอกชื่อก่อน แล้วรอให้คุณตัดสินใจ มีแค่ตัวช่วยเล็กๆ จากคำสั่งเดียวกัน เช่น Tailwind ที่จะบอกทีหลัง',
        'สวิตช์ข้างชื่อโปรเจกต์ในหน้าต่างใหญ่หยุดทั้งโปรเจกต์ พอหยุดหมดแล้ว สวิตช์เดิมก็เปิดกลับมาทั้งชุด',
      ],
    },
    {
      id: 'force',
      name: '“หยุดเลย” กับ “บังคับปิด”',
      text: [
        '[หยุดเลย] คืออ่านคำเตือนแล้ว ให้หยุดได้ ส่วน [บังคับปิด] คือไม่ต้องรอแล้ว ปิดเดี๋ยวนี้',
        '[หยุดเลย] ขึ้นมาก่อนจะหยุดอะไร เวลาที่ตัวอื่นจะดับตาม อาจมีอะไรหาย หรือหยุดแล้วมันจะกลับมาเอง กดแล้วก็หยุดแบบปกติ คือขอให้โปรแกรมปิดตัวเอง แต่ HeldBy ไม่ได้ save งานให้ ถ้ามีงานค้างอยู่ ให้ save ก่อนกด',
        '[บังคับปิด] ขึ้นมาเมื่อขอให้ปิดแล้ว 10 วินาทีผ่านไปยังไม่ปิด หรือเมื่อเป็นโปรแกรมที่ขอให้ปิดไม่ได้ กดแล้วดับทันที งานที่ยังไม่ save จะหาย',
        'dev server เช่น Vite หรือ Next.js จะต่างออกไป HeldBy ให้เวลา 3 วินาที แล้วบังคับปิดเลยโดยไม่ถาม ส่วนบน Windows จะบังคับปิดทันที เพราะไม่มีวิธีขอให้มันปิดเอง',
      ],
    },
    {
      id: 'docker',
      name: 'Docker',
      text: [
        'container หนึ่งตัวคือหนึ่งแถว หยุดแถวไหนก็หยุดแค่ container นั้น ตัว Docker กับ container อื่นยังทำงานต่อ',
        'Docker จะขอให้ container ปิดตัวเองก่อน ถ้านานเกินไปถึงจะบังคับปิด แต่ถ้าเป็น database HeldBy จะรอ 10 วินาที และบังคับปิดเฉพาะตอนที่คุณกด [บังคับปิด]',
        'เปิดสวิตช์แล้วจะได้ container ตัวเดิมกลับมา ยกเว้นตัวที่เปิดด้วย `--rm` ซึ่งจะลบตัวเองทันทีที่หยุด HeldBy จะเตือนก่อน เพราะเปิดกลับมาให้ไม่ได้',
        'ในรายการมีเฉพาะ container ที่เปิด port บนเครื่องนี้ ถ้า Docker ปิดอยู่ แถวอื่นๆ ก็ยังใช้ได้ตามปกติ',
        'ใช้กับ OrbStack, Colima, Rancher Desktop และ Podman ได้ด้วย ถ้าคำสั่ง `docker` ในเครื่องชี้ไปที่ตัวนั้น HeldBy แสดง container ได้ทีละยี่ห้อ',
        'container ของ kind, k3d และ minikube เป็นส่วนหนึ่งของ Kubernetes cluster HeldBy จะเตือนก่อนหยุด ถ้าเป็น kind หรือ k3d เปิดสวิตช์แล้วกลับมาได้เลย ส่วน minikube ต้องรัน `minikube start` ด้วย และ `kubectl port-forward` แต่ละตัวใช้ชื่อปลายทาง เช่น `svc/api`',
      ],
    },
    {
      id: 'locked',
      name: 'ทำไมบางตัวหยุดไม่ได้',
      text: [
        'เพราะตัวนั้นไม่ใช่ของคุณ หรือถ้าหยุดแล้วจะมีอย่างอื่นดับตามเยอะเกินไป ตัวแบบนี้ไม่มีสวิตช์ และ HeldBy จะบอกเหตุผลให้',
        'อาจเป็นของระบบ เป็นของ user อื่นในเครื่อง หรือเป็นตัว Docker เองที่ถ้าปิดแล้ว container จะดับหมด ส่วนตัวที่รันใน WSL ต้องไปหยุดใน WSL',
        'Mac อาจใช้ port 5000 กับ 7000 รับ AirPlay อยู่ ถ้าอยากได้คืน ให้ปิด AirPlay Receiver ใน System Settings',
        'บางแถวรวมหลายโปรแกรมของแอปเดียวกันไว้ กางออกแล้วหยุดทีละตัวได้',
      ],
    },
    {
      id: 'back',
      name: 'ทำไมบางตัวกลับมาเอง',
      text: [
        'เพราะมีตัวอื่นคอยเปิดให้มันอยู่ บน Mac มักเป็น `brew services` ส่วนบน Linux คือ systemd',
        'ก่อนหยุดโปรแกรมแบบนี้ HeldBy จะเช็คให้ แล้วบอกคำสั่งที่หยุดมันได้จริง เช่น `brew services stop redis` กด [คัดลอกคำสั่ง] แล้วเอาไปรันใน terminal ถ้ากด [หยุดเลย] มันจะหยุด แต่อีกเดี๋ยวก็น่าจะกลับมา',
        'หยุดแล้ว HeldBy จะเฝ้าดูต่ออีก 2 วินาที ถ้ามีโปรแกรมอื่นเปิดมันขึ้นมาใหม่ ในแถวจะบอกว่าตัวไหน ถ้าหยุดตัวนั้นได้ก็จะมีปุ่มให้กด',
      ],
    },
    {
      id: 'again',
      group: 'เปิดใหม่',
      name: 'เปิดใหม่ และรหัสลับของคุณ',
      text: [
        'HeldBy รันคำสั่งเดิม ใน folder เดิม ด้วย environment เดิม รหัสผ่านกับ key ที่อยู่ในนั้นเก็บไว้ใน memory อย่างเดียว',
        'environment คือค่าต่างๆ ที่โปรแกรมได้รับตอนเปิด HeldBy ไม่เขียนลงไฟล์และไม่เอามาโชว์ พอออกจาก HeldBy ค่าพวกนี้ก็หายไป แถวที่หยุดไว้ก็หายไปด้วย',
        'ถ้าเป็นแอป Mac ที่มีหน้าต่างจะไม่เหมือนกัน HeldBy ให้ macOS เปิดให้ เหมือนคุณคลิกเปิดจาก Dock เอง',
        'ถ้าตอนนั้นมีโปรแกรมอื่นใช้ port ไปแล้ว HeldBy จะบอกว่าตัวไหน และยังไม่เปิดอะไร',
        'ถ้าคำสั่งเดียวเคยเปิดไว้หลายโปรแกรม สวิตช์อาจเปิดกลับมาแค่ตัวนี้ตัวเดียว ในแถวจะบอกไว้ และถ้า HeldBy รู้คำสั่งที่เปิดทั้งชุด ก็จะมีให้คัดลอก',
        'บางแถวไม่มีสวิตช์ มีแต่ปุ่มคัดลอกคำสั่ง เพราะ HeldBy อ่านข้อมูลที่ต้องใช้ได้ไม่ครบ ตัวนั้นให้เอาคำสั่งไปรันใน terminal เอง',
      ],
    },
    {
      id: 'log',
      name: 'log ไปอยู่ที่ไหน',
      text: [
        'อยู่ในไฟล์ พอ HeldBy เปิดโปรแกรมให้ใหม่แล้ว log ของมันจะไม่ขึ้นใน terminal เดิมอีก',
        'ถ้าเป็น port 3000 ไฟล์คือ `{logs}rerun-3000.log` ถ้าเปิดไม่สำเร็จ HeldBy จะหยิบ error แรกในไฟล์มาให้ดู',
        'HeldBy ล้างไฟล์ให้เมื่อใหญ่เกิน 5 MB และล้างอีกทีตอนออกจากแอป',
        'แต่ตอนที่ HeldBy ปิดอยู่ ไม่มีใครคุมขนาดไฟล์ ถ้าโปรแกรมนั้นยังรันต่อและพิมพ์ log เยอะ ดิสก์อาจเต็มได้ หยุดมันก่อนออกจากแอป หรือเปิด HeldBy อีกครั้งก็ได้ ถ้าไฟล์ใหญ่เกินจะล้างให้ทันที',
      ],
    },
    {
      id: 'quit',
      name: 'ออกจาก HeldBy แล้วเป็นยังไง',
      text: [
        'ตัวที่รันอยู่ก็รันต่อ รวมถึงตัวที่ HeldBy เปิดให้ใหม่ ส่วนตัวที่หยุดไว้จะเปิดกลับจากตรงนี้ไม่ได้แล้ว',
        'ปิดหน้าต่างยังไม่ใช่การออก HeldBy ยังอยู่บนแถบเมนูหรือใน tray ถ้าจะออก ให้กดปุ่มในจอเล็กหรือใช้เมนูของ icon ตรงนั้น ถ้าเครื่องไม่มี tray ให้กด Ctrl หรือ ⌘ กับ K ในหน้าต่างใหญ่ แล้วเลือก [ออกจาก HeldBy] ถ้ามีตัวที่หยุดไว้และยังมีสวิตช์ให้เปิดกลับ แอปจะถามก่อน ส่วนแถวที่มีแค่ปุ่มคัดลอกคำสั่งจะหายไปโดยไม่ถาม',
        'แต่ถ้าสั่งออกจาก Dock ของ Mac หรือปิดเครื่อง แอปจะไม่ถาม แถวที่หยุดไว้หายไปเลย ตัวไหนยังต้องใช้ให้เปิดกลับก่อน',
      ],
    },
    {
      id: 'free',
      group: 'เครื่องของคุณ',
      name: 'ขึ้นว่าว่าง แต่ใช้ไม่ได้',
      text: [
        '[ว่าง] แปลว่าไม่มีโปรแกรมไหนเปิด port นั้นอยู่ แต่บน Windows แค่นี้อาจยังไม่พอ',
        'Windows กัน port บางช่วงไว้ใช้เอง เช่น ให้ Hyper-V กับ WSL เลขพวกนี้ไม่อยู่ในรายการที่ HeldBy อ่าน เลยอาจขึ้นว่าว่าง',
        'ถ้า server ขึ้น error ว่าไม่มีสิทธิ์ใช้ port นั้น ให้เปลี่ยนไปใช้เลขอื่น อยากรู้ว่า Windows กันเลขไหนไว้บ้าง ให้รัน `netsh interface ipv4 show excludedportrange protocol=tcp`',
      ],
    },
    {
      id: 'folders',
      name: 'macOS ถามอะไรบ้าง',
      text: [
        'macOS อาจถามว่าจะให้ HeldBy อ่าน Documents, Desktop หรือ Downloads ไหม เจอได้เมื่อมีโปรเจกต์อยู่ในนั้น',
        'ถ้าเป็นโปรแกรม .NET HeldBy ต้องอ่าน folder เพื่อหาชื่อไฟล์โปรเจกต์ ส่วน server ที่คุณเปิดใหม่จาก HeldBy ก็ต้องอ่านไฟล์ของมันเอง แต่ macOS อาจถามในชื่อ HeldBy',
        'ถ้าไม่อนุญาต ก็ยังดูและหยุดได้ทุกตัวเหมือนเดิม แต่ server ในนั้นที่เปิดใหม่จาก HeldBy อาจรันไม่ขึ้น เพราะอ่านไฟล์ตัวเองไม่ได้',
        'ถ้า server ที่เปิดใหม่ต้องคุยกับอุปกรณ์อื่นในวงเน็ตเดียวกัน macOS ก็อาจถามด้วย เปลี่ยนคำตอบได้ใน System Settings ตรง Privacy & Security',
      ],
    },
    {
      id: 'files',
      name: 'HeldBy เก็บอะไรไว้บ้าง',
      text: [
        'ค่าที่ตั้งไว้ ชื่อที่คุณตั้งให้โปรเจกต์ และ icon ที่เลือก เก็บเป็นไฟล์อยู่ในเครื่องนี้',
        'ไฟล์อยู่ใน `{config}` มี `settings.json`, `names.json`, `icon.png` และ `tray.png` ใน `names.json` มี path ของโปรเจกต์พวกนั้นอยู่ด้วย ถ้าลบไฟล์พวกนี้ตอนที่ HeldBy ปิดอยู่ ค่าที่ตั้งไว้กับชื่อโปรเจกต์จะกลับไปเป็นแบบตอนแรก',
        'ส่วน [เปิดพร้อมเครื่อง] ระบบเป็นคนเก็บ หน้าต่างของแอปเก็บสีกับ path ของแต่ละโปรเจกต์ไว้ใน `{pages}` นอกนั้นก็มีไฟล์ log ของตัวที่ HeldBy เปิดให้ใหม่ กับไฟล์เล็กๆ ที่จำว่าตัวไหนยังเขียน log อยู่',
      ],
    },
    {
      id: 'net',
      name: 'ส่งอะไรออกเน็ตบ้าง',
      text: [
        'มีแค่ถามว่ามีเวอร์ชันใหม่ไหม HeldBy ถาม GitHub ตอนเปิดแอป แล้วถามอีกทุกชั่วโมง กับตอนที่คุณกด [เช็คเวอร์ชันใหม่]',
        'ในคำถามมีที่อยู่ของไฟล์เล็กๆ ไฟล์หนึ่ง กับชื่อและเวอร์ชันของตัวอัปเดตใน HeldBy คือ `tauri-plugin-updater` นอกนั้น GitHub จะเห็น IP ของเครื่องคุณ เหมือนที่ทุกเว็บเห็น แต่ไม่ได้บอกไปว่าคุณใช้ HeldBy เวอร์ชันไหน ใช้ระบบอะไร หรือรันโปรแกรมอะไรอยู่',
        'พอกด [อัปเดต] HeldBy จะถามอีกครั้ง แล้วโหลดเวอร์ชันใหม่จาก GitHub ตอนนั้น GitHub ดูจากไฟล์ที่โหลดก็รู้ว่าคุณใช้ระบบอะไร',
        'HeldBy ไม่มี account และไม่เก็บสถิติ ส่วน icon ทั้งหมดอยู่ในแอปแล้ว และ Docker ก็คุยเฉพาะตัวที่อยู่ในเครื่องนี้ ปุ่ม [เปิดดู] พาไปที่ `http://localhost` ซึ่งก็คือเครื่องนี้เหมือนกัน',
        'โปรแกรมที่คุณเปิดใหม่ยังใช้เน็ตได้เหมือนที่มันเคยใช้',
      ],
    },
    {
      id: 'update',
      name: 'เวอร์ชันใหม่',
      text: [
        'พอมีเวอร์ชันใหม่ จะมีบอกทั้งในจอเล็ก หน้าต่างใหญ่ และเมนูของ icon ถ้ายังไม่กด [อัปเดต] ก็จะไม่ติดตั้งอะไร กด [ไว้ก่อน] แล้วจะไม่ขึ้นมาอีกจนกว่าจะมีเวอร์ชันใหม่กว่านั้น หรือเปิด HeldBy ใหม่ ระหว่างนั้นไปดูได้ใน [มีอะไรใหม่] หรือเมนูของ icon',
        'กดแล้ว HeldBy จะโหลดไฟล์มาเช็คก่อนว่าใครเซ็น ติดตั้งเฉพาะไฟล์ของเวอร์ชันนั้นที่เซ็นด้วย key ของ HeldBy เอง เสร็จแล้วแอปจะปิด แล้วเปิดเวอร์ชันใหม่ให้เลย ถ้าแอปอยู่ในที่ที่ระบบป้องกันไว้ เครื่องอาจถามรหัสผ่านก่อน',
        'ตัวที่รันอยู่ก็รันต่อ รวมถึงตัวที่ HeldBy เปิดให้ใหม่ ถ้ากำลังหยุดตัวไหนอยู่ จะรอให้หยุดเสร็จก่อน ระหว่างติดตั้งจะสั่งหยุดตัวอื่นไม่ได้ ส่วนตัวที่หยุดไว้จะเปิดกลับจากตรงนี้ไม่ได้แล้ว ถ้ามีตัวที่หยุดไว้และยังมีสวิตช์ให้เปิดกลับ แอปจะถามก่อน ส่วนแถวที่มีแค่ปุ่มคัดลอกคำสั่งจะหายไปโดยไม่ถาม',
        'ถ้าอัปเดตไม่สำเร็จ HeldBy จะบอกเหตุผล แล้วกด [อัปเดต] ใหม่ได้ บน Windows ขั้นสุดท้ายเป็นหน้าที่ของตัวติดตั้ง ซึ่งทำหลังจาก HeldBy ปิดไปแล้ว ถ้าติดอะไรตรงนั้น ตัวติดตั้งจะบอกเอง',
        'เลขด้านบนของหน้าต่างใหญ่คือเวอร์ชันที่ใช้อยู่ คลิกแล้วจะเปิด [มีอะไรใหม่] ถ้ามีจุดอยู่ข้างๆ แปลว่าเพิ่งเปลี่ยนเวอร์ชันและคุณยังไม่ได้เปิดดู',
      ],
    },
  ],
}
