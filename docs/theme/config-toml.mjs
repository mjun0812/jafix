import { parse, stringify } from 'smol-toml'
import presetStates from './config-presets.json' with { type: 'json' }
import levelStates from './config-levels.json' with { type: 'json' }

export const fullwidthParen = 'fullwidth-paren'
export const jtfParen = '4.3.1.丸かっこ（）'
export const jtfPreset = 'preset-jtf-style'

export function hasParenConflict(presets, rules) {
  const useJtf = rules[jtfParen] ?? presets[jtfPreset]
  return !!useJtf && (rules[fullwidthParen] ?? true)
}

export function inputLines(text) {
  return text.split(/\r?\n/).filter((line) => line.trim() !== '')
}

export function hasRelativeGlob(lines) {
  return lines.some((line) => !/^(?:\/|~\/|\*\*\/|[A-Za-z]:\/)/.test(line.replaceAll('\\', '/')))
}

export function fromToml(source) {
  const original = parse(source)
  const { level, builtin = {}, filters = {} } = original
  if (level !== undefined && (typeof level !== 'string' || !Object.hasOwn(levelStates, level))) throw new Error('level')
  if (!isTable(builtin)) throw new Error('builtin')
  if (!isTable(filters)) throw new Error('filters')

  const presets = {}
  const rules = {}
  for (const [id, value] of Object.entries(builtin)) {
    if (Object.hasOwn(presetStates, id)) {
      if (typeof value !== 'boolean') throw new Error(id)
      presets[id] = value
    } else {
      rules[id] = enabled(value, id)
    }
  }
  const sentenceMax = builtin['sentence-length']?.max
  if (sentenceMax !== undefined && !Number.isSafeInteger(sentenceMax)) throw new Error('sentence-length.max')
  const { comments, allowlist } = filters
  if (allowlist !== undefined) enabled(allowlist, 'allowlist')
  return {
    original, level: level ?? '', presets, rules, sentenceMax: sentenceMax ?? '',
    exclude: lines(original.exclude, 'exclude'),
    reportExclude: lines(original['report-exclude'], 'report-exclude'),
    comments: comments === undefined ? undefined : enabled(comments, 'comments'),
    allowlist: lines(allowlist?.allow, 'allowlist.allow'),
  }
}

function isTable(value) {
  return typeof value === 'object' && !Array.isArray(value) && !(value instanceof Date)
}

function enabled(value, id) {
  if (typeof value === 'boolean') return value
  if (isTable(value)) return true
  throw new Error(id)
}

function lines(value = [], id) {
  if (!Array.isArray(value) || value.some((line) => typeof line !== 'string' || !line.trim() || /[\r\n]/.test(line))) {
    throw new Error(id)
  }
  return value
}

export function selectedPresetStates(presets) {
  const states = {}
  // 共通のルールには、有効なpresetの指定を優先する
  for (const enabled of [false, true]) {
    for (const [id, members] of Object.entries(presetStates)) {
      if (presets[id] !== enabled) continue
      for (const [rule, value] of Object.entries(members)) states[rule] = enabled && value
    }
  }
  return states
}

export function toToml({ original = {}, level, presets, rules, sentenceMax, exclude, reportExclude, comments, allowlist }) {
  const config = { ...original }
  if (level) config.level = level
  else delete config.level
  if (exclude.length || original.exclude) config.exclude = exclude
  if (reportExclude.length || original['report-exclude']) config['report-exclude'] = reportExclude

  const builtin = { ...presets }
  for (const [id, active] of Object.entries(rules)) {
    const options = original.builtin?.[id]
    builtin[id] = active && isTable(options) ? options : active
  }
  if (rules['sentence-length']) {
    const options = { ...builtin['sentence-length'] }
    if (sentenceMax === '') delete options.max
    else options.max = sentenceMax
    builtin['sentence-length'] = Object.keys(options).length ? options : true
  }
  config.builtin = builtin

  const filters = { ...original.filters }
  if (comments === undefined) delete filters.comments
  else if (!comments || !isTable(filters.comments)) filters.comments = comments
  if (allowlist.length || filters.allowlist?.allow) {
    filters.allowlist = { ...filters.allowlist, allow: allowlist }
  }
  if (Object.keys(filters).length) config.filters = filters
  else delete config.filters
  return stringify(config)
}
