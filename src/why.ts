import type { Entry, Fail } from './api.ts'
import { called, list } from './format.ts'
import type { Language } from './i18n.svelte.ts'

/** What each code from Rust means: what happened, and what to do now. What the system said itself goes on a line of its own. */
export const why: Record<string, Record<Language, string>> = {
  scan: {
    en: "HeldBy couldn't read the ports just now. It tries again every 2 seconds.\n{detail}",
    th: 'เมื่อกี้อ่าน port ไม่ได้ HeldBy จะลองใหม่ทุก 2 วินาที\n{detail}',
  },

  // Starting again
  gone_folder: {
    en: 'The folder it ran in is gone. Put it back, then start this again.\n{detail}',
    th: 'ไม่เจอ folder ที่เคยรันตัวนี้แล้ว เอา folder กลับมาไว้ที่เดิมก่อน แล้วค่อยเปิดใหม่\n{detail}',
  },
  no_program: {
    en: "{detail} isn't on this computer any more. Install it, then start this again.",
    th: 'หา {detail} ในเครื่องนี้ไม่เจอแล้ว ติดตั้งก่อน แล้วค่อยเปิดใหม่',
  },
  no_start: {
    en: "The system didn't let it start. Copy the command and try it in a terminal.\n{detail}",
    th: 'ระบบไม่ยอมให้เปิด คัดลอกคำสั่งไปลองใน terminal ได้\n{detail}',
  },
  exited: {
    en: 'It closed before it opened {port}. Copy the command and run it in a terminal to see why.\n{detail}',
    th: 'มันปิดไปก่อนจะเปิด {port} ได้ คัดลอกคำสั่งไปรันใน terminal จะเห็นว่าติดอะไร\n{detail}',
  },
  taken: {
    en: '{port} is in use by {detail}. Stop that first, then start this again.',
    th: '{port} มี {detail} ใช้อยู่ หยุดตัวนั้นก่อน แล้วค่อยเปิดใหม่',
  },
  moved: {
    en: 'It opened on {port} instead of {detail}. Use the new number.',
    th: 'เปิดที่ {port} แทน {detail} ใช้เลขใหม่ได้เลย',
  },
  docker_failed: {
    en: "Docker couldn't do it. See if Docker is running, then try again.\n{detail}",
    th: 'สั่ง Docker แล้วไม่สำเร็จ ดูว่า Docker เปิดอยู่ไหม แล้วลองใหม่\n{detail}',
  },

  // Stopping
  changed: {
    en: 'This row just changed, so nothing was done. Look first, then try again.',
    th: 'แถวนี้เพิ่งเปลี่ยนไป เลยยังไม่ได้ทำอะไร ดูอีกทีแล้วค่อยกดใหม่',
  },
  locked: {
    en: "HeldBy can't stop this one. Close it in the program that opened it.",
    th: 'HeldBy หยุดตัวนี้ไม่ได้ ต้องไปปิดจากโปรแกรมที่เปิดมัน',
  },
  denied: {
    en: "The system didn't let HeldBy stop it. Close it where it was opened, or ask an administrator.",
    th: 'ระบบไม่ยอมให้ HeldBy หยุดตัวนี้ ไปปิดตรงที่เปิดมันไว้ หรือให้คนดูแลเครื่องช่วยปิด',
  },
  still_there: {
    en: 'It was forced to close, but {port} is still in use. Try again, or restart the computer.',
    th: 'บังคับปิดแล้ว แต่ {port} ยังไม่ว่าง ลองอีกที ถ้ายังไม่ได้ให้รีสตาร์ทเครื่อง',
  },
  slow: {
    en: "It was asked to close and hasn't yet. It may still be saving. Wait a little, or force it and lose what isn't saved.",
    th: 'ขอให้ปิดแล้วแต่ยังไม่ปิด อาจกำลังเก็บงานอยู่ รออีกนิด หรือจะบังคับปิดก็ได้ แต่งานที่ยังไม่ save จะหาย',
  },
  force: {
    en: "This one can't be asked to close, only forced. What isn't saved will be lost.",
    th: 'ตัวนี้สั่งปิดแบบปกติไม่ได้ ต้องบังคับปิดอย่างเดียว งานที่ยังไม่ save จะหาย',
  },
  busy: {
    en: "It's still working on your last press. Give it a moment.",
    th: 'ยังทำที่กดไปเมื่อกี้ไม่เสร็จ รอแป๊บนึง',
  },
  came_back: {
    en: '{detail} opened it again. To keep it off, stop {detail} first.',
    th: '{detail} เปิดตัวนี้ขึ้นมาใหม่ ถ้าอยากให้หยุดจริง ต้องหยุด {detail} ก่อน',
  },
  broken: {
    en: 'Something went wrong in HeldBy itself. Look at this row again, then try once more.',
    th: 'HeldBy ทำงานผิดพลาดเอง ดูแถวนี้อีกที แล้วลองใหม่',
  },

  // Before stopping
  removes: {
    en: "This container deletes itself when it stops. Its data may be lost, and it can't be started again from here.",
    th: 'container นี้ตั้งไว้ให้ลบตัวเองเมื่อหยุด ข้อมูลข้างในอาจหาย และเปิดกลับจาก HeldBy ไม่ได้',
  },
  machine: {
    en: 'This turns off the whole virtual machine in {detail}, like pulling the plug. Shut it down from inside if you can.',
    th: 'จะปิดเครื่องจำลองทั้งเครื่องใน {detail} เหมือนดึงปลั๊ก ถ้าปิดจากข้างในเครื่องนั้นได้จะดีกว่า',
  },
  cluster: {
    en: 'This is a part of the Kubernetes cluster {detail}, which does not work while it is stopped. The switch brings it back.',
    th: 'ตัวนี้เป็นส่วนหนึ่งของ Kubernetes cluster {detail} ระหว่างที่หยุดอยู่ cluster จะใช้ไม่ได้ เปิดกลับได้ด้วยสวิตช์',
  },
  minikube: {
    en: 'This is the whole Kubernetes cluster {detail}. The switch does not bring all of it back. For that, run minikube start -p {detail} in a terminal.',
    th: 'ตัวนี้คือ Kubernetes cluster {detail} ทั้งก้อน เปิดกลับด้วยสวิตช์อย่างเดียวยังใช้ไม่ได้ ต้องรัน minikube start -p {detail} ใน terminal ด้วย',
  },
  shared: {
    en: '{detail} may also close {others}.',
    th: '{detail} อาจปิด {others} ด้วย',
  },
  containers: {
    en: '{detail} will also close the containers it opened. Those started with --rm are deleted.',
    th: '{detail} จะปิด container ที่มันเปิดไว้ด้วย ตัวที่เปิดแบบ --rm จะถูกลบไปเลย',
  },
  service: {
    en: 'The system opens this again by itself. To really stop it, run this command:',
    th: 'ระบบจะเปิดตัวนี้กลับมาเอง ถ้าจะหยุดจริงๆ ให้รันคำสั่งนี้',
  },
  unsaved: {
    en: "This app may have work that isn't saved. Save it before you stop the app.",
    th: 'แอปนี้อาจมีงานที่ยังไม่ save ไป save ก่อน แล้วค่อยหยุด',
  },

  // The app itself
  not_saved: {
    en: "The change couldn't be saved. See if the disk is full, then try again.\n{detail}",
    th: 'บันทึกไม่ได้ ดูว่าดิสก์เต็มไหม แล้วลองใหม่\n{detail}',
  },
  shortcut_taken: {
    en: 'Another app already uses {detail}. Choose other keys.',
    th: 'มีแอปอื่นใช้ {detail} อยู่แล้ว เลือกคีย์อื่นแทน',
  },
  icon: {
    en: "The app icon couldn't be changed. The old one stays, and you can choose again.\n{detail}",
    th: 'เปลี่ยน icon ของแอปไม่ได้ ยังเป็นตัวเดิมอยู่ เลือกใหม่อีกทีได้\n{detail}',
  },
  update: {
    en: "The update couldn't be installed. HeldBy still works as before, so try again later.\n{detail}",
    th: 'อัปเดตไม่สำเร็จ HeldBy ยังใช้ได้เหมือนเดิม ไว้ลองใหม่ทีหลังได้\n{detail}',
  },
  update_net: {
    en: "HeldBy couldn't reach GitHub. See if this computer is online, then try again.",
    th: 'ต่อ GitHub ไม่ได้ ดูว่าเครื่องต่อเน็ตอยู่ไหม แล้วลองใหม่',
  },
  update_look: {
    en: "HeldBy couldn't find out which version is the newest. Try again later.",
    th: 'ยังเช็คไม่ได้ว่าเวอร์ชันล่าสุดคือตัวไหน ไว้ลองใหม่ทีหลังได้',
  },
  update_key: {
    en: "The file isn't signed with HeldBy's key for this version, so it wasn't installed. HeldBy still works as before, so try again later.",
    th: 'ไฟล์ที่โหลดมาไม่ได้เซ็นด้วย key ของ HeldBy สำหรับเวอร์ชันนี้ เลยไม่ได้ติดตั้ง HeldBy ยังใช้ได้เหมือนเดิม ไว้ลองใหม่ทีหลังได้',
  },
  update_place: {
    en: "HeldBy can't replace itself in the folder it is in. Move it to another one, such as Applications, open it from there and try again.",
    th: 'HeldBy เปลี่ยนตัวเองใน folder ที่อยู่ตอนนี้ไม่ได้ ย้ายไปที่อื่น เช่น Applications เปิดจากตรงนั้น แล้วลองใหม่',
  },
  update_denied: {
    en: "HeldBy wasn't allowed to replace itself. Press Update again and allow it, or move HeldBy to a folder of your own and open it from there.",
    th: 'HeldBy ไม่ได้รับอนุญาตให้เปลี่ยนตัวเอง กดอัปเดตอีกครั้งแล้วอนุญาต หรือย้าย HeldBy ไปไว้ใน folder ของคุณเอง แล้วเปิดจากตรงนั้น',
  },
  update_gone: {
    en: "HeldBy isn't where it was when you opened it. Quit it, open it from its new place and try again.",
    th: 'HeldBy ไม่ได้อยู่ที่เดิมตอนเปิดแล้ว ออกจากแอป เปิดจากที่ใหม่ แล้วลองอีกครั้ง',
  },
  update_none: {
    en: 'This version was taken back, so there is nothing to install. HeldBy tells you when the next one is there.',
    th: 'เวอร์ชันนี้ถูกถอนออกไปแล้ว เลยไม่มีอะไรให้ติดตั้ง ถ้ามีตัวใหม่ HeldBy จะบอก',
  },
  update_moved: {
    en: 'The update stopped halfway, and the app is now in {detail}. Put it back where it was before you quit HeldBy.',
    th: 'อัปเดตหยุดไปกลางทาง ตอนนี้ตัวแอปอยู่ที่ {detail} ย้ายกลับไปไว้ที่เดิมก่อนออกจาก HeldBy',
  },
  update_wait: {
    en: "Something is still being stopped, so HeldBy isn't updated yet. Press Update again when that is done.",
    th: 'ยังหยุดบางตัวไม่เสร็จ HeldBy เลยยังไม่ได้อัปเดต รอให้หยุดเสร็จก่อน แล้วกดอัปเดตอีกครั้ง',
  },
  updating: {
    en: 'HeldBy is being updated, so nothing was stopped. Try again when that is done.',
    th: 'HeldBy กำลังอัปเดตอยู่ เลยยังไม่ได้หยุดอะไร รอให้อัปเดตเสร็จก่อน แล้วค่อยกดใหม่',
  },

  // Rows without a switch
  locked_docker: {
    en: "Docker holds this port, and HeldBy can't tell for which container. Stop the container in Docker. Stopping Docker itself would stop them all.",
    th: 'Docker ถือ port นี้อยู่ แต่ยังไม่รู้ว่าเป็นของ container ไหน ไปหยุดที่ container ใน Docker แทน อย่าปิดตัว Docker เพราะ container จะดับหมด',
  },
  locked_group: {
    en: 'These are several programs of one app. Open the row to stop just one.',
    th: 'แถวนี้รวมหลายโปรแกรมของแอปเดียวกัน กางออกแล้วหยุดทีละตัวได้',
  },
  locked_system: {
    en: 'This is part of the system, so HeldBy leaves it on. If you need the port, look for it in the system settings.',
    th: 'ตัวนี้เป็นของระบบ HeldBy เลยไม่หยุดให้ ถ้าต้องใช้ port นี้ ลองหาที่ปิดในตั้งค่าของเครื่อง',
  },
  locked_airplay: {
    en: 'macOS uses this port to receive AirPlay. To free it, turn off AirPlay Receiver in System Settings.',
    th: 'macOS ใช้ port นี้รับภาพกับเสียงจาก AirPlay ถ้าอยากได้คืน ให้ปิด AirPlay Receiver ใน System Settings',
  },
  locked_other_user: {
    en: "This runs as another user or as the system, so HeldBy can't stop it. That user or an administrator can.",
    th: 'ตัวนี้เป็นของ user อื่นหรือของระบบ HeldBy เลยหยุดให้ไม่ได้ ต้องให้ user นั้นหรือคนดูแลเครื่องปิด',
  },
  locked_wsl: {
    en: "This runs inside WSL, where HeldBy can't reach. Stop it in the WSL terminal.",
    th: 'ตัวนี้รันอยู่ใน WSL ซึ่ง HeldBy เข้าไม่ถึง ไปหยุดใน terminal ของ WSL ได้',
  },
  locked_windows: {
    en: 'Windows holds this port for another program, such as IIS Express. Close that program to free it.',
    th: 'Windows ถือ port นี้แทนโปรแกรมอื่น เช่น IIS Express ปิดโปรแกรมนั้นแล้ว port จะว่าง',
  },
}

/** All that has to be read before one press of the button. `slow` and `force` carry warnings that were accepted already. */
export const reasons = (fail: Fail | null): Fail[] =>
  !fail ? [] : fail.code === 'slow' || fail.code === 'force' ? [fail] : [fail, ...fail.more]

/** Who else a stop may close: the rows that hold these ports, with their ports, and programs without one. */
export function others({ ports, also }: Fail, entry: Entry, all: Entry[], lang: Language): string[] {
  const rows = all.flatMap((e) => (e.many.length ? e.many : e)).filter((e) => e.state !== 'Stopped')
  const found = new Map<string, number[]>()
  for (const port of ports) {
    const holders = rows.filter((e) => e.ports.includes(port))
    if (!holders.length) found.set('port', [...(found.get('port') ?? []), port])
    for (const one of holders) {
      const name = called(one, lang)
      if (one.id !== entry.id) found.set(name, [...(found.get(name) ?? []), port])
    }
  }
  for (const name of also) {
    const said = name !== 'extensions' ? name : lang === 'th' ? 'extension ทั้งหมด' : 'all extensions'
    if (!found.has(said)) found.set(said, [])
  }
  return [...found].map(([name, ports]) => [name, ...new Set(ports)].join(' '))
}

export function words(fail: Fail, port: number, others: string[], lang: Language): string {
  const text = why[fail.code]?.[lang]
  if (!text) return `${fail.code} ${fail.detail}` // from a newer Rust side
  const [other, more] = lang === 'th' ? ['โปรแกรมอื่น', 'โปรแกรมอื่น'] : ['another program', 'other programs']
  // At the end the system speaks, and it may have nothing to say.
  const detail = fail.detail || (text.endsWith('\n{detail}') ? '' : other)
  const values: Record<string, string> = { detail, port: `${port}`, others: list(others, lang) || more }
  return text.replace(/\{(\w+)\}/g, (_, name) => values[name]).trim()
}
