export const fullwidthParen = 'fullwidth-paren'
export const jtfParen = '4.3.1.丸かっこ（）'
export const jtfPreset = 'preset-jtf-style'

export function hasParenConflict(presets, rules) {
  const useJtf = rules[jtfParen] ?? presets.includes(jtfPreset)
  return useJtf && (rules[fullwidthParen] ?? true)
}

export function inputLines(text) {
  return text.split(/\r?\n/).filter((line) => line.trim() !== '')
}

export function hasRelativeGlob(lines) {
  return lines.some((line) => !/^(?:\/|~\/|\*\*\/|[A-Za-z]:\/)/.test(line.replaceAll('\\', '/')))
}

export function toToml({ level, presets, rules, sentenceMax, exclude, reportExclude, comments, allowlist }) {
  const globs = [
    level && `level = ${string(level)}`,
    exclude.length && `exclude = ${array(exclude)}`,
    reportExclude.length && `report-exclude = ${array(reportExclude)}`,
  ].filter(Boolean)
  const builtin = [
    ...presets.map((id) => `${key(id)} = true`),
    ...Object.entries(rules).map(([id, enabled]) => {
      const value = id === 'sentence-length' && enabled && sentenceMax !== ''
        ? `{ max = ${sentenceMax} }`
        : enabled
      return `${key(id)} = ${value}`
    }),
  ]
  const filters = [
    comments !== undefined && `comments = ${comments}`,
    allowlist.length && `allowlist = { allow = ${array(allowlist)} }`,
  ].filter(Boolean)

  const sections = [
    globs.join('\n'),
    ['[builtin]', ...builtin].join('\n'),
    filters.length && ['[filters]', ...filters].join('\n'),
  ].filter(Boolean)
  return `${sections.join('\n\n')}\n`
}

function key(id) {
  return /^[A-Za-z0-9_-]+$/.test(id) ? id : string(id)
}

function array(lines) {
  return `[${lines.map(string).join(', ')}]`
}

function string(value) {
  return JSON.stringify(value).replaceAll('\u007f', '\\u007f')
}
