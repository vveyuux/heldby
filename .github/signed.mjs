// node signed.mjs latest.json : was every file signed with the key that HeldBy knows, and for this version?
// With a private key that does not belong to the public one, no HeldBy could ever be updated again.
import { readFileSync } from 'node:fs'

const read = (path) => JSON.parse(readFileSync(path, 'utf8'))
const { version, platforms } = read(process.argv[2])
const { pubkey } = read(new URL('../src-tauri/tauri.conf.json', import.meta.url)).plugins.updater
const lines = (text) => Buffer.from(text, 'base64').toString().split('\n')
/** Both begin with 2 letters for the kind, and then have the 8 bytes that name the key. */
const key = (text) => Buffer.from(lines(text)[1] ?? '', 'base64').subarray(2, 10).toString('hex')

const bad = Object.entries(platforms).filter(([, { signature }]) => !key(pubkey) || key(signature) !== key(pubkey) || !lines(signature)[2].split('\t').includes(`version:${version}`))
for (const [name] of bad) console.log(`::error::${name} is not signed with the key in tauri.conf.json for ${version}`)
process.exit(bad.length ? 1 : 0)
