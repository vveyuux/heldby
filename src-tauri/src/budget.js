// For scripts/budget.mjs, see budget.rs: runs in both screens of the build that it measures.
{
  localStorage.setItem('met', 'yes') // no opening screen
  const { invoke, metadata, transformCallback } = __TAURI_INTERNALS__
  const { label } = metadata.currentWebview
  const say = (...words) => invoke('plugin:event|emit', { event: 'budget', payload: words.join(' ') })
  const wait = (ms) => new Promise((done) => setTimeout(done, ms))
  /** When the next picture is made, with all that the page has changed by now. */
  const drawn = () => new Promise((done) => requestAnimationFrame(() => setTimeout(() => done(Date.now()))))

  const shown = transformCallback(async () => say(label, await drawn()))
  invoke('plugin:event|listen', { event: 'shown', target: { kind: 'WebviewWindow', label }, handler: shown })

  /** Types this port into the field and presses Enter, with the events that a keyboard makes there. */
  window.budget = async (port) => {
    const has = () => [...document.querySelectorAll('li[data-id]:not(.off) b')].some((it) => it.textContent.trim() === `${port}`)
    for (let i = 0; i < 100 && !has(); i++) await wait(50)
    const field = document.querySelector('input')
    const typed = Date.now()
    field.value = port
    field.dispatchEvent(new InputEvent('input', { bubbles: true }))
    const seen = await drawn()
    if (!document.querySelector('footer .go')?.textContent.includes(port)) return say('nothing to stop')
    say('typed', typed, seen)
    await wait(400)
    say('pressed', Date.now())
    field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
  }
}
