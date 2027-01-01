// Prints the newest entry of What's new as release notes, in English and Thai.
import { changes } from '../src/changes.ts'
import { th } from '../src/th.ts'

const [newest] = changes
const kinds = { new: 'New', better: 'Better', fixed: 'Fixed' }
const part = (language) =>
  [
    ...(newest.brief ? [newest.brief[language]] : []),
    ...Object.entries(kinds)
      .filter(([kind]) => newest[kind])
      .map(([kind, name]) => `## ${language === 'th' ? th[name] : name}\n${newest[kind].map((line) => `- ${line.name ? `**${line.name[language]}:** ` : ''}${line[language]}`).join('\n')}`),
  ].join('\n\n')

console.log(`${part('en')}\n\n---\n\n${part('th')}`)
