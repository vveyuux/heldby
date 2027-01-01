import type { Language } from './i18n.svelte.ts'

type Line = Record<Language, string>
/** `brief` is the one thing to tell about a version. */
export type Version = { version: string; day: string; brief?: Line; new?: Line[]; better?: Line[]; fixed?: Line[] }

/** What changed, newest first. The first one is the version of the app, `pnpm test` checks that. */
export const changes: Version[] = [
  {
    version: '0.1.0',
    day: '2026-12-31',
    brief: { en: 'The first version. See what holds a port, stop exactly that, and start it again.', th: 'เวอร์ชันแรก ดูว่าใครใช้ port อยู่ หยุดแค่ตัวนั้น แล้วเปิดกลับมาใหม่ได้' },
    new: [
      { en: 'Type a port or the name of a project, and Enter stops the program that holds it. The small screen opens from the menu bar or the tray, or with a shortcut.', th: 'พิมพ์เลข port หรือชื่อโปรเจกต์ แล้วกด Enter เพื่อหยุดตัวที่ใช้อยู่ จอเล็กเปิดได้จากแถบเมนู, tray หรือคีย์ลัด' },
      { en: 'The big window shows how much memory each program takes, project by project. Apps stand in a tray of their own.', th: 'หน้าต่างใหญ่แสดงว่าแต่ละโปรแกรมกิน RAM เท่าไร แยกตามโปรเจกต์ ส่วนแอปอยู่ในถาดแยก' },
      { en: 'If other servers would close too, HeldBy says which ones before it stops anything.', th: 'ถ้าหยุดแล้ว server อื่นจะดับตาม HeldBy จะบอกก่อนว่ามีตัวไหนบ้าง' },
      { en: 'A stopped program starts again with one switch, with the same command in the same folder. So does a whole project.', th: 'ตัวที่หยุดไปแล้ว เปิดกลับมาได้ด้วยสวิตช์เดียว ใช้คำสั่งเดิม ใน folder เดิม ทั้งโปรเจกต์ก็ทำได้' },
      { en: 'Docker containers are in the same list. Stopping one leaves Docker and the others on.', th: 'container ของ Docker อยู่ในรายการเดียวกัน หยุดตัวหนึ่งแล้ว Docker กับตัวอื่นยังทำงานต่อ' },
      { en: 'Dev servers that have been on for more than a day are listed on their own. One switch stops them, except those with a warning to read first.', th: 'dev server ที่เปิดค้างเกิน 1 วันมีรายการแยกให้ สวิตช์เดียวหยุดได้หมด ยกเว้นตัวที่มีคำเตือนให้อ่านก่อน' },
      { en: 'When there is a new version, HeldBy tells you and installs it once you press. It takes only files that are signed with its own key.', th: 'มีเวอร์ชันใหม่เมื่อไหร่ HeldBy จะบอก กดแล้วติดตั้งให้เลย และรับเฉพาะไฟล์ที่เซ็นด้วย key ของ HeldBy เอง' },
      { en: 'How it works explains all of it, with a short picture that moves for every topic.', th: 'วิธีทำงานอธิบายไว้ครบทุกเรื่อง แต่ละหัวข้อมีภาพเคลื่อนไหวสั้นๆ ให้ดู' },
      { en: 'Light and dark, six colors, nine app icons, in English and Thai.', th: 'มีธีมสว่างกับมืด สี 6 แบบ icon ของแอป 9 แบบ ใช้ได้ทั้งภาษาไทยและอังกฤษ' },
    ],
  },
]
