import { parse, stringify } from 'smol-toml'
import catalog from './config-presets.json' with { type: 'json' }

export function inputLines(text) {
  return text.split(/\r?\n/).filter((line) => line.trim() !== '')
}

export function hasRelativeGlob(lines) {
  return lines.some((line) => !/^(?:\/|~\/|\*\*\/|[A-Za-z]:\/)/.test(line.replaceAll('\\', '/')))
}

const categories = Object.groupBy(catalog.rules, (id) => id.split('.')[0])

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
  const { presets = [], rules: settings = {}, filters = {} } = original
  if ('level' in original || !Array.isArray(presets) ||
      presets.some((id) => typeof id !== 'string' || !Object.hasOwn(catalog.presets, id))) {
    throw new Error('presets')
  }
  if ('builtin' in original || !isTable(settings)) throw new Error('rules')
  if (!isTable(filters)) throw new Error('filters')

  const rules = {}
  for (const [id, value] of Object.entries(settings)) {
    if (!Object.hasOwn(categories, id)) {
      throw new Error(id)
    } else if (typeof value === 'boolean') {
      if (id === 'custom' && value) throw new Error(id)
      rules[id] = value
    } else if (isTable(value)) {
      for (const [name, setting] of Object.entries(value)) {
        const key = id + '.' + name
        if (!catalog.rules.includes(key)) throw new Error(key)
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
    original, presets, rules, sentenceMax: sentenceMax ?? '',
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
  if (isTable(value)) return !catalog.grouped.includes(id) || Object.values(value).some((check) => check !== false)
  throw new Error(id)
}

function lines(value = [], id) {
  if (!Array.isArray(value) || value.some((line) => typeof line !== 'string' || !line.trim() || /[\r\n]/.test(line))) {
    throw new Error(id)
  }
  return value
}

export function selectedPresetStates(presets) {
  return Object.fromEntries(presets.flatMap((id) => catalog.presets[id]).map((rule) => [rule, true]))
}

export function toToml({ original = {}, presets, rules, sentenceMax, exclude, reportExclude, comments, allowlist }) {
  const config = { ...original }
  if (presets.length || original.presets) config.presets = presets
  else delete config.presets
  if (exclude.length || original.exclude) config.exclude = exclude
  if (reportExclude.length || original['report-exclude']) config['report-exclude'] = reportExclude

  const settings = {}
  for (const [id, active] of Object.entries(rules)) {
    const [category, name] = id.split('.')
    if (!name) {
      settings[category] = active
      continue
    }
    const options = original.rules?.[category]?.[name]
    const group = settings[category] ??= {}
    group[name] = isTable(options) && enabled(options, id) === active ? options : active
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
