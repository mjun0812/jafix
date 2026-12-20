import rulesJa from '../rules/index.md?raw'
import rulesEn from '../en/rules/index.md?raw'

const actionsByKind = {
  修正: ['fix'],
  指摘: ['report'],
  修正と指摘: ['fix', 'report'],
  Fix: ['fix'],
  Report: ['report'],
  'Fix and report': ['fix', 'report'],
}

export const catalog = { ja: readGroups(rulesJa), en: readGroups(rulesEn) }

function readGroups(markdown) {
  const groups = []
  for (const line of markdown.split('\n')) {
    const heading = line.match(/^## (.+) \{#([\w-]+)\}$/)
    if (heading) groups.push({ title: heading[1], id: heading[2], rules: [] })

    if (!line.startsWith('|')) continue
    const [link, kind, initial, description] = line.split('|').slice(1, -1).map((cell) => cell.trim())
    const rule = link?.match(/^\[`([^`]+)`\]\(\.\/examples\.mdx#([^)]*)\)$/)
    if (!rule) continue
    groups.at(-1).category = rule[1].split('.')[0]
    groups.at(-1).rules.push({
      id: rule[1],
      anchor: rule[2],
      kind,
      actions: actionsByKind[kind] ?? [],
      enabled: initial !== '-',
      description: description.replaceAll('`', '').replace(/\[([^\]]+)\]\([^)]+\)/g, '$1'),
    })
  }
  return groups.filter(({ rules }) => rules.length > 0)
}
