import { mount } from 'svelte'
import './app.css'
import App from './App.svelte'
import { begin } from './settings.svelte.ts'

const looks = begin().catch(() => {}) // then it is as it was made
const open = () => looks.then(() => mount(App, { target: document.getElementById('app')! }))
// WebKit can come here before the styles are loaded, and then every colour and size that is read is wrong.
const styles = document.querySelector<HTMLLinkElement>('link[rel=stylesheet]')
if (!styles || styles.sheet) void open()
else addEventListener('load', open, { once: true }) // of the window: it comes after them, also when they failed
