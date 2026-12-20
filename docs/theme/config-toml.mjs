import { parse, stringify } from 'smol-toml'
import presetStates from './config-presets.json' with { type: 'json' }
import levelStates from './config-levels.json' with { type: 'json' }

export const jtfPreset = 'preset-jtf-style'

export function inputLines(text) {
  return text.split(/\r?\n/).filter((line) => line.trim() !== '')
}

export function hasRelativeGlob(lines) {
  return lines.some((line) => !/^(?:\/|~\/|\*\*\/|[A-Za-z]:\/)/.test(line.replaceAll('\\', '/')))
}

const categories = Object.groupBy(Object.keys(levelStates.standard), (id) => id.split('.')[0])

export function setRule(current, id, value) {
  const category = id.split('.')[0]
  const next = { ...current }
  if (id === category) {
    for (const member of categories[category]) delete next[member]
  } else if (category in current) {
    // TOMLでは同じ分野に真偽値と表を併記できないので、個別指定に展開する。
    for (const member of categories[category]) next[member] = current[category]
    delete next[category]
  }
  if (value === undefined) delete next[id]
  else next[id] = value
  return next
}

export function fromToml(source) {
  const original = parse(source)
  const { level, rules: settings = {}, filters = {} } = original
  if (level !== undefined && (typeof level !== 'string' || !Object.hasOwn(levelStates, level))) throw new Error('level')
  if ('builtin' in original || !isTable(settings)) throw new Error('rules')
  if (!isTable(filters)) throw new Error('filters')

  const presets = {}
  const rules = {}
  for (const [id, value] of Object.entries(settings)) {
    if (Object.hasOwn(presetStates, id)) {
      if (typeof value !== 'boolean') throw new Error(id)
      presets[id] = value
    } else if (!Object.hasOwn(categories, id)) {
      throw new Error(id)
    } else if (typeof value === 'boolean') {
      if (id === 'custom' && value) throw new Error(id)
      rules[id] = value
    } else if (isTable(value)) {
      for (const [name, setting] of Object.entries(value)) {
        const key = id + '.' + name
        if (!Object.hasOwn(levelStates.standard, key)) throw new Error(key)
        rules[key] = enabled(setting, key)
      }
    } else {
      throw new Error(id)
    }
  }
  const sentenceMax = settings.sentence?.length?.max
  if (sentenceMax !== undefined && !Number.isSafeInteger(sentenceMax)) throw new Error('sentence.length.max')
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
      Object.assign(states, enabled ? members.on : members.off)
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

  const settings = { ...presets }
  for (const [id, active] of Object.entries(rules)) {
    const [category, name] = id.split('.')
    if (!name) {
      settings[category] = active
      continue
    }
    const options = original.rules?.[category]?.[name]
    const group = settings[category] ??= {}
    group[name] = active && isTable(options) ? options : active
  }
  if (rules['sentence.length']) {
    const options = { ...settings.sentence.length }
    if (sentenceMax === '') delete options.max
    else options.max = sentenceMax
    settings.sentence.length = Object.keys(options).length ? options : true
  }
  config.rules = settings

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
