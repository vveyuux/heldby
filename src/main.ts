import { mount } from 'svelte'
import './app.css'
import App from './App.svelte'

const open = () => mount(App, { target: document.getElementById('app')! })
// WebKit can come here before the styles are loaded, and then every colour and size that is read is wrong.
const styles = document.querySelector<HTMLLinkElement>('link[rel=stylesheet]')
if (!styles || styles.sheet) open()
else addEventListener('load', open, { once: true }) // of the window: it comes after them, also when they failed
