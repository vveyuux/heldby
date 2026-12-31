// node signed.mjs latest.json <version> : can every installed HeldBy take this release?
// It opens every file of the list and checks its signature as the updater does. GH_TOKEN is for the files of a draft.
import { createHash, createPublicKey, verify } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

/** What an installed HeldBy looks for first. Without its own name a .deb would take the AppImage, and fail. */
export const NAMES = ['darwin-aarch64-app', 'darwin-x86_64-app', 'windows-x86_64-nsis', 'linux-x86_64-deb', 'linux-x86_64-rpm', 'linux-x86_64-appimage']

/** Node also reads what is no strict base64. The updater refuses that, so here nothing is in it. */
const bytes = (text = '') => {
  const its = Buffer.from(text, 'base64')
  return its.toString('base64') === text ? its : Buffer.alloc(0)
}
const lines = (text) => bytes(text).toString().split('\n')

/** A minisign signature: 2 letters for the kind, 8 bytes that name the key, and 64 for the file. A second one is for the first and the comment, which has the version. */
export function signed(file, signature, pubkey, version) {
  const [key, [, first, comment = '', second]] = [bytes(lines(pubkey)[1]), lines(signature)]
  const it = bytes(first)
  if (key.length !== 42 || it.length !== 74 || it.toString('latin1', 0, 2) !== 'ED' || !it.subarray(2, 10).equals(key.subarray(2, 10))) return false
  const its = createPublicKey({ key: Buffer.concat([Buffer.from('302a300506032b6570032100', 'hex'), key.subarray(10)]), format: 'der', type: 'spki' })
  const said = comment.replace('trusted comment: ', '')
  return (
    verify(null, createHash('blake2b512').update(file).digest(), its, it.subarray(10)) &&
    verify(null, Buffer.concat([it.subarray(10), Buffer.from(said)]), its, bytes(second)) &&
    said.split('\t').includes(`version:${version}`)
  )
}

async function open(url, token) {
  const answer = await fetch(url, { headers: { Accept: 'application/octet-stream', ...(token && { Authorization: `Bearer ${token}` }) } })
  if (!answer.ok) throw Error(`${answer.status}`)
  return Buffer.from(await answer.arrayBuffer())
}

/** What is wrong with the list, nothing when all is well. */
export async function problems(list, pubkey, version, token) {
  const { platforms = {} } = list
  const bad = NAMES.filter((name) => !platforms[name]).map((name) => `${name} is not in latest.json`)
  if (list.version !== version) bad.push(`latest.json is for ${list.version}, not for ${version}`)
  const files = {}
  for (const [name, { url, signature }] of Object.entries(platforms)) {
    try {
      const file = await (files[url] ??= open(url, token))
      if (!signed(file, signature, pubkey, version)) bad.push(`${name} is not signed for ${version} with the key in tauri.conf.json`)
    } catch (e) {
      bad.push(`${name}: ${url} does not open, ${e.message}`)
    }
  }
  return bad
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const read = (path) => JSON.parse(readFileSync(path, 'utf8'))
  const { pubkey } = read(new URL('../src-tauri/tauri.conf.json', import.meta.url)).plugins.updater
  const bad = await problems(read(process.argv[2]), pubkey, process.argv[3], process.env.GH_TOKEN)
  for (const one of bad) console.log(`::error::${one}`)
  process.exitCode = bad.length ? 1 : 0
}
