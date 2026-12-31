/** Thai for every text in the app. The English text is the key, so a missing one fails `pnpm check`. What Rust reports is in why.ts. */
export const th = {
  Ports: 'Port',
  Port: 'Port',
  'Type a port': 'พิมพ์เลข port',
  'No port is open': 'ไม่มี port เปิดอยู่',

  // A row
  starting: 'กำลังเปิด',
  stopping: 'กำลังปิด',
  stopped: 'หยุดแล้ว',
  Cancel: 'ยกเลิก',
  'Stop anyway': 'หยุดเลย',
  'Force close': 'บังคับปิด',
  'Stop {name}': 'หยุด {name}',
  'Copy command': 'คัดลอกคำสั่ง',
  Copied: 'คัดลอกแล้ว',
  'This command may not be complete.': 'คำสั่งนี้อาจไม่ครบ',
  "It couldn't be copied. Select the command here and copy it yourself.": 'คัดลอกไม่สำเร็จ เลือกคำสั่งตรงนี้แล้วคัดลอกเองได้',
  "The command couldn't be read. Try again in a moment.": 'อ่านคำสั่งไม่ได้ รอแป๊บนึงแล้วลองใหม่',
  'This also closed {names}. Starting this row starts only this one.': '{names} ดับไปด้วย เปิดจากแถวนี้จะได้แค่ตัวนี้ตัวเดียว',
  'To start all of it again, copy the command and run it in {dir}': 'ถ้าอยากเปิดทั้งชุด คัดลอกคำสั่งไปรันใน {dir}',
  'To start all of it again, copy the command and run it in {dir}. It may not be complete.': 'ถ้าอยากเปิดทั้งชุด คัดลอกคำสั่งไปรันใน {dir} แต่คำสั่งอาจไม่ครบ',
  'Still running, without a port: {names}': '{names} ยังรันอยู่ ไม่ได้ถือ port',
}
