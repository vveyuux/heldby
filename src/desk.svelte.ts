import { tick } from 'svelte'
import { cancel, start, stop, stopKeeper, stopMany, type Entry, type Fail, type Snapshot, type Yes } from './api.ts'
import { called, list, sum, weight } from './format.ts'
import { language, t } from './i18n.svelte.ts'
import { flat, fresh, holders } from './pick.ts'
import { bounce, click, clickAll } from './sound.ts'
import { steadily } from './steady.ts'
import { words } from './why.ts'

/** A stop that was pressed here. `text` is what stood in the field when it was the field that stopped it. `from` and `last` are `looks` when it began and ended. */
export type Job = { entries: Entry[]; port: number; text: string; began: number; ended: number; from: number; last: number }

/** What was pressed on a screen: it stops and starts, waits for the result, and tells it. */
export class Desk {
  open = $state(false)
  jobs = $state.raw<Job[]>([])
  /** Rows that are starting, and whether Rust has answered. */
  starts = $state.raw<Record<string, boolean>>({})
  /** Why it did not work, until the next look brings it. */
  fails = $state.raw<Record<string, Fail>>({})
  /** What it tells. A `lost` one stays until the person does something. */
  said = $state.raw<{ text: () => string; at: number; lost: boolean } | null>(null)
  clock = $state(0)
  /** How many ms more than 3 seconds a result stays. */
  stay = 0
  /** How many times the ports were read. */
  looks = 0
  /** Of a stop of many that did not work: the first of these with a reason comes into sight. */
  #failed: string[] = []
  #now: () => Snapshot | null
  #freed: (job: Job) => void

  /** `freed` comes when a stop is over and nothing holds its port. */
  constructor(now: () => Snapshot | null, freed: (job: Job) => void) {
    this.#now = now
    this.#freed = freed
  }

  /** The rows as they are after what was pressed here, which Rust may not have told yet. */
  all = $derived.by(() => (this.#now()?.entries ?? []).map((e) => this.#mend(e)))
  #mend(e: Entry): Entry {
    if (e.many.length) return { ...e, many: e.many.map((one) => this.#mend(one)) }
    if (e.state === 'Running' && this.jobs.some((job) => job.entries.some(({ id }) => id === e.id))) return { ...e, state: 'Stopping' }
    if (e.state === 'Stopped' && e.id in this.starts) return { ...e, state: 'Starting', fail: null }
    return e.id in this.fails ? { ...e, fail: this.fails[e.id] } : e
  }

  /** What was said last, or what is being stopped. */
  get says() {
    if (this.said) return this.said.text()
    const ports = this.jobs.flatMap((job) => (job.entries.length > 1 ? job.entries.map((e) => `${e.ports[0]}`) : `${job.port}`))
    if (ports.length > 3) return t('Stopping {n} programs', { n: ports.length })
    return ports.length ? t('Stopping {name}', { name: list(ports, language.now) }) : ''
  }

  /** `long` is like `stay`, for one that is longer to read. */
  say(text: () => string, { lost = false, long = this.stay } = {}) {
    if (!this.open) return // it would be old news the next time
    this.clock = performance.now()
    this.said = { text, at: this.clock + long, lost }
    setTimeout(() => steadily(() => (this.clock = performance.now())), 3020 + long)
  }

  async halt(entries: Entry[], { yes = 'no' as Yes, text = '', port = entries[0].ports[0] } = {}) {
    const job: Job = { entries, port, text, began: Date.now(), ended: 0, from: this.looks, last: 0 }
    this.jobs = [...this.jobs, job]
    this.said = null
    this.#failed = []
    try {
      await (entries.length > 1 ? stopMany(entries.map((e) => e.id)) : stop(entries[0].id, yes))
    } catch (fail) {
      // A question is no failure.
      if (this.open && (fail as Fail | null)?.ask !== 'warned') bounce()
      return steadily(() => {
        this.jobs = this.jobs.filter((one) => one !== job)
        if (entries.length > 1 && (fail as Fail | null)?.code !== 'updating') {
          this.say(() => t("Some didn't stop. Rows that are still here say why."))
          if (this.open) this.#failed = entries.map((e) => e.id)
          this.#show()
        } else {
          const { id } = entries[0]
          const changed = (fail as Fail | null)?.code === 'changed'
          // The program can be gone by now, and then no row says it.
          const lost = () => changed && !flat(this.all).some((e) => e.id === id && e.fail)
          this.say(() => (lost() ? words(fail as Fail, port, [], language.now) : t("{port} isn't stopped. The reason is in its row.", { port })), { long: Math.max(this.stay, changed ? 4000 : 0) })
          this.refuse(id, fail)
        }
      })
    }
    Object.assign(job, { ended: Date.now(), last: this.looks })
    steadily(() => this.settle())
  }

  /** Brings a row into sight. */
  reveal = (id: string) => document.querySelector(`li[data-id="${CSS.escape(id)}"]:not([inert])`)?.scrollIntoView({ block: 'nearest' })

  /** Shows why in the row, and the row. */
  refuse(id: string, fail: unknown) {
    // that is about no row
    if ((fail as Fail | null)?.code === 'updating') return this.say(() => words(fail as Fail, 0, [], language.now), { long: 4000 })
    if ((fail as Fail | null)?.code) this.fails = { ...this.fails, [id]: fail as Fail }
    void tick().then(() => steadily(() => this.reveal(id)))
  }

  #show() {
    const row = flat(this.all).find((e) => e.fail && this.#failed.includes(e.id))
    if (!row) return
    this.#failed = []
    this.refuse(row.id, null)
  }

  /** Tells how a stop went. The port has to be gone from a look at the ports that is later than the press. One that is still there counts only when the look is later than the end, as it is when the row does not run any more. */
  settle() {
    if (!this.open) return this.forget()
    this.#show()
    const now = this.#now()!
    for (const job of this.jobs.filter((one) => one.ended)) {
      const { entries, port } = job
      const held = entries.length > 1 ? undefined : [port, ...entries[0].ports].find((p) => now.taken.includes(p))
      const row = flat(now.entries).find((e) => e.id === entries[0].id)
      const runs = row?.state === 'Running' || row?.state === 'Stopping'
      const [after, count] = held !== undefined && runs ? [job.ended, job.last] : [job.began, job.from]
      if (!fresh(now.at, after, this.looks - count, Date.now())) continue
      this.jobs = this.jobs.filter((one) => one !== job)
      const back = sum(entries)
      const names = held === undefined ? [] : [...new Set(holders(this.all, held).map((e) => called(e, language.now)))]
      this.say(() => {
        if (held !== undefined) return t('{port} is still in use by {name}', { port: held, name: names.join(', ') || t('another program') })
        if (entries.length > 1) return t('{n} stopped, {size} back', { n: entries.length, size: weight(back) })
        return back ? t('{port} is free, {size} back', { port, size: weight(back) }) : t('{port} is free', { port })
      })
      if (held === undefined) this.#freed(job)
      else bounce()
    }
  }

  /** A stop that ended while nobody looked is not news the next time. */
  forget() {
    this.jobs = this.jobs.filter((job) => !job.ended)
    this.#failed = []
  }

  /** Starts these, and is heard once. */
  async run(...entries: Entry[]) {
    const started = (await Promise.all(entries.map((entry) => this.#start(entry)))).filter(Boolean).length
    if (!started || !this.open) return
    if (started > 1) clickAll(started)
    else click()
  }

  /** Says whether it worked. */
  async #start(entry: Entry) {
    this.starts = { ...this.starts, [entry.id]: false }
    this.#failed = []
    try {
      await start(entry.id)
    } catch (fail) {
      steadily(() => {
        const { [entry.id]: _, ...rest } = this.starts
        this.starts = rest
        this.refuse(entry.id, fail)
      })
      return false
    }
    this.starts = { ...this.starts, [entry.id]: true }
    if (this.open && entry.dev && !told()) this.say(() => t("{name} runs again. Its log won't show in the old terminal.", { name: entry.name }), { long: 7000 })
    return true
  }

  cancel = (id: string, yes?: Yes) => cancel(id, yes).catch((fail) => this.refuse(id, fail))
  stopKeeper = (id: string) => stopKeeper(id).catch((fail) => this.refuse(id, fail))

  /** After every look at the ports, with the one before. `settle` comes after it. */
  look(before: Snapshot | null) {
    if (this.#now()!.at !== before?.at) this.looks++
    this.fails = {}
    this.starts = Object.fromEntries(Object.entries(this.starts).filter(([, answered]) => !answered))
  }
}

/** Was it told once where the log goes? */
function told() {
  try {
    const before = localStorage.getItem('log')
    localStorage.setItem('log', 'told')
    return before
  } catch {
    return true
  }
}
