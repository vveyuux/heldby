import type { Language } from './i18n.svelte.ts'

type Line = Record<Language, string>
/** One change. `name` says it in two or three words. */
export type Change = Line & { name?: Line }
/** `brief` is the one thing to tell about a version. */
export type Version = { version: string; day: string; brief?: Line; new?: Change[]; better?: Change[]; fixed?: Change[] }

/** What changed, newest first. The first one is the version of the app, `pnpm test` checks that. */
export const changes: Version[] = [
  {
    version: '0.1.1',
    day: '2027-01-02',
    brief: { en: 'The small screen opens softly for its button, and the Mac installer looks like HeldBy.', th: 'จอเล็กเปิดรับปุ่มอย่างนุ่มนวล และหน้าต่างติดตั้งบน Mac หน้าตาเหมือน HeldBy แล้ว' },
    better: [
      { name: { en: 'The opening screen', th: 'หน้าแรก' }, en: 'It comes once with every version, and not only the first time on a computer.', th: 'ขึ้นหนึ่งครั้งทุกเวอร์ชัน ไม่ใช่แค่ครั้งแรกของเครื่อง' },
      { name: { en: 'Choosing a row on the small screen', th: 'เลือกแถวบนจอเล็ก' }, en: 'The Stop button unfolds where it stays, and nothing above it moves. Before, it was there at once and the window jumped.', th: 'ปุ่มหยุดคลี่ออกมาตรงที่ของมัน ข้างบนไม่มีอะไรขยับ เมื่อก่อนปุ่มโผล่ทันทีและหน้าต่างกระโดด' },
      { name: { en: 'The Mac installer', th: 'หน้าต่างติดตั้งบน Mac' }, en: 'Its window has a picture that shows what to do.', th: 'มีภาพบอกว่าต้องทำอะไร' },
    ],
    fixed: [
      { name: { en: 'No ring around the map', th: 'ไม่มีกรอบรอบแผนที่' }, en: 'Keys such as Cmd, held to take a picture of the screen, put a ring around all of the map.', th: 'แค่กดปุ่มอย่าง Cmd ตอนถ่ายภาพหน้าจอ ก็มีกรอบขึ้นรอบแผนที่ทั้งหมด' },
    ],
  },
  {
    version: '0.1.0',
    day: '2027-01-02',
    brief: { en: 'The first version. See what holds a port, stop exactly that, and start it again.', th: 'เวอร์ชันแรก ดูว่าใครใช้ port อยู่ หยุดแค่ตัวนั้น แล้วเปิดกลับมาใหม่ได้' },
    new: [
      { name: { en: 'Type a port, press Enter', th: 'พิมพ์เลข port แล้วกด Enter' }, en: 'That stops the program that holds it. The small screen opens from the menu bar or the tray, or with a shortcut. Its buttons open the big window, look for a new version and quit.', th: 'ตัวที่ใช้ port นั้นอยู่ก็หยุด จอเล็กเปิดได้จากแถบเมนู, tray หรือคีย์ลัด มีปุ่มเปิดหน้าต่างใหญ่ เช็คเวอร์ชันใหม่ และออกจากแอปในตัว' },
      { name: { en: 'See what takes memory', th: 'เห็นว่าใครกิน RAM' }, en: 'The big window opens when you start HeldBy. It shows how much every program takes, project by project. Apps stand in a tray of their own.', th: 'เปิด HeldBy แล้วหน้าต่างใหญ่ขึ้นเลย เห็นว่าแต่ละโปรแกรมกินเท่าไร แยกตามโปรเจกต์ ส่วนแอปอยู่ในถาดแยก' },
      { name: { en: 'No surprises', th: 'ไม่ดับตัวอื่นเงียบๆ' }, en: 'If other servers would close too, HeldBy says which ones before it stops anything.', th: 'ถ้าหยุดแล้ว server อื่นจะดับตาม HeldBy จะบอกก่อนว่ามีตัวไหนบ้าง' },
      { name: { en: 'Start it again', th: 'เปิดกลับได้' }, en: 'One switch, with the same command in the same folder. It works for a whole project too.', th: 'สวิตช์เดียว ใช้คำสั่งเดิม ใน folder เดิม ทั้งโปรเจกต์ก็ทำได้' },
      { name: { en: 'Docker too', th: 'Docker ก็ด้วย' }, en: 'Containers are in the same list, and stopping one leaves the others on. It works with OrbStack, Colima, Rancher Desktop and Podman too.', th: 'container อยู่ในรายการเดียวกัน หยุดตัวหนึ่ง ตัวอื่นยังทำงานต่อ ใช้กับ OrbStack, Colima, Rancher Desktop และ Podman ได้ด้วย' },
      { name: { en: 'What you left on', th: 'ตัวที่เปิดค้างไว้' }, en: 'Dev servers older than a day have a list. One switch stops them, except those with a warning to read first.', th: 'dev server ที่เปิดเกินหนึ่งวันมีรายการแยก สวิตช์เดียวหยุดได้หมด ยกเว้นตัวที่มีคำเตือนให้อ่านก่อน' },
      { name: { en: 'Updates you can trust', th: 'อัปเดตที่เชื่อได้' }, en: 'HeldBy tells you about a new version and installs it once you press. It takes only files signed with its own key.', th: 'มีเวอร์ชันใหม่แล้ว HeldBy จะบอก กดแล้วติดตั้งให้ และรับเฉพาะไฟล์ที่เซ็นด้วย key ของ HeldBy เอง' },
      { name: { en: 'Explained in pictures', th: 'อธิบายด้วยภาพ' }, en: 'Every topic of How it works has a short picture that moves.', th: 'ทุกหัวข้อใน "HeldBy ทำงานยังไง" มีภาพเคลื่อนไหวสั้นๆ' },
      { name: { en: 'Make it yours', th: 'แต่งเองได้' }, en: 'Light and dark, six colors, nine app icons, in English and Thai.', th: 'ธีมสว่างกับมืด สี 6 แบบ icon ของแอป 9 แบบ ใช้ได้ทั้งภาษาไทยและอังกฤษ' },
    ],
  },
]
