import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { test } from 'node:test'
import { parse } from 'smol-toml'
import { fromToml, setRule, selectedPresetStates, toToml } from '../docs/theme/config-toml.mjs'

const defaults = {
  presets: [], rules: {}, sentenceMax: '',
  exclude: [], reportExclude: [], comments: undefined, allowlist: [],
}

test('combines writing and AI checks without disabling other presets', () => {
  for (const presets of [[], ['technical', 'standard'], ['standard', 'technical'], ['technical', 'anti-ai-slop'], ['technical', 'readability']]) {
    const config = fromToml('presets = ' + JSON.stringify(presets))
    assert.deepEqual(parse(toToml(config)).presets, presets)
  }
  const standard = selectedPresetStates(['standard'])
  assert.deepEqual(Object.keys(standard).sort(), ['punctuation.comma-count', 'sentence.length', 'sentence.style', 'wording.misuse'])
  const technical = selectedPresetStates(['technical'])
  assert.equal(Object.keys(technical).length, 19)
  assert.deepEqual(selectedPresetStates(['technical', 'standard']), technical)
  const states = selectedPresetStates(['technical', 'anti-ai-slop'])
  assert.equal(states['sentence.length'], true)
  assert.equal(states['wording.redundancy'], true)
  assert.equal(states['expression.ai-vocabulary'], true)
  const readability = selectedPresetStates(['readability'])
  assert.equal(Object.keys(readability).length, 7)
  assert.equal(readability['characters.script-ratio'], true)
  assert.equal(readability['paragraph.repeated-opening'], true)
  assert.deepEqual(selectedPresetStates(['technical', 'readability']), { ...technical, ...readability })
})

test('individual overrides and file exclusions survive a preset change', () => {
  const config = fromToml('presets = ["technical"]\nexclude = ["generated/**"]\n[rules]\nsentence.length = { max = 120 }\nsentence.repetition = false')
  const output = parse(toToml({ ...config, presets: ['standard'] }))
  assert.deepEqual(output.presets, ['standard'])
  assert.deepEqual(output.exclude, ['generated/**'])
  assert.equal(output.rules.sentence.length.max, 120)
  assert.equal(output.rules.sentence.repetition, false)
  assert.equal(toToml(defaults), '[rules]\n')
})

test('preserves a bracket width preference with a preset', () => {
  const source = 'presets = ["standard"]\n[rules]\ntypography.brackets.prefer = "半角"\n'
  assert.deepEqual(parse(toToml(fromToml(source))), parse(source))
})

test('loads builder settings and preserves options while editing', () => {
  const source = `
presets = ["standard", "anti-ai-slop"]
exclude = []
report-exclude = ["generated/**"]
[rules]
expression.draft-residue = false
sentence.length = { max = 80, countBy = "codepoints" }
custom.prh = { rulePaths = ["dict.yml"] }
[filters]
comments = { disablingComment = "off", enablingComment = "on" }
allowlist = { allow = ["jafix"], allowlistConfigPaths = ["allow.yml"] }
`
  const config = fromToml(source)
  assert.deepEqual(config.presets, ['standard', 'anti-ai-slop'])
  assert.equal(config.rules['custom.prh'], true)
  assert.equal(config.rules['expression.draft-residue'], false)
  assert.equal(config.sentenceMax, 80)
  assert.equal(config.comments, true)
  assert.deepEqual(config.allowlist, ['jafix'])
  assert.deepEqual(config.reportExclude, ['generated/**'])
  assert.equal(selectedPresetStates(config.presets)['sentence.length'], true)
  assert.deepEqual(parse(toToml(config)), parse(source))
  const edited = parse(toToml({ ...config, sentenceMax: 90, allowlist: ['Rust'] }))
  const expected = parse(source)
  expected.rules.sentence.length.max = 90
  expected.filters.allowlist.allow = ['Rust']
  assert.deepEqual(edited, expected)
  const cleared = parse(toToml({ ...config, rules: {}, comments: undefined }))
  assert.deepEqual({ ...cleared.rules }, {})
  assert.equal(cleared.filters.comments, undefined)
})

test('explicit filter overrides and options survive a round trip', () => {
  for (const value of ['false', 'true', '{ allow = [] }']) {
    const source = `[rules]\n[filters]\ncomments = false\nallowlist = ${value}`
    assert.deepEqual(parse(toToml(fromToml(source))), parse(source))
  }
})

test('rejects malformed TOML and values that do not fit the controls', () => {
  for (const source of ['[rules', 'level = "standard"', 'exclude = "docs"', 'builtin = 1', 'presets = "standard"', 'presets = ["light"]', 'presets = ["strict"]', 'presets = ["unknown"]',
    'presets = [1]', 'rules.preset-ja-spacing = true',
    'rules.expression.draft-residue = 42', 'filters.comments = 1', 'filters.allowlist.allow = [1]']) {
    assert.throws(() => fromToml(source))
  }
})

test('category switches round-trip and expand when one rule changes', () => {
  const source = '[rules]\ntypography = true\nexpression = false\n'
  const config = fromToml(source)
  assert.deepEqual(parse(toToml(config)), parse(source))
  config.rules = setRule(config.rules, 'typography.brackets', false)
  const { rules } = parse(toToml(config))
  assert.equal(rules.typography.brackets, false)
  assert.equal(rules.typography.spacing, true)
  assert.equal(rules.expression, false)
  assert.deepEqual(setRule(config.rules, 'typography', true), { typography: true, expression: false })
  assert.throws(() => fromToml('[builtin]\nja-brackets = true'))
  assert.throws(() => fromToml('[rules.typography]\nunknown = true'))
})

test('empty selections override presets and can be enabled again', () => {
  for (const [id, selection] of [
    ['expression.ai-vocabulary', '{ hype = false }'],
    ['expression.ai-vocabulary', '{}'],
    ['typography.brackets', '{ prefer = false, outer = false, sentence = false }'],
  ]) {
    const source = `presets = ["anti-ai-slop"]\n[rules]\n${id} = ${selection}`
    const config = fromToml(source)
    assert.equal(config.rules[id], false)
    assert.deepEqual(parse(toToml(config)), parse(source))
    config.rules = setRule(config.rules, id, true)
    const [category, name] = id.split('.')
    assert.equal(parse(toToml(config)).rules[category][name], true)
  }
})

test('option tables and partially selected checks remain enabled', () => {
  const source = `[rules]
sentence.kanji-run = {}
english.terminology = { defaultTerms = false }
expression.ai-vocabulary = { words = {}, hype = false }
typography.brackets = { prefer = "全角", outer = false }`
  const config = fromToml(source)
  assert.deepEqual(Object.values(config.rules), [true, true, true, true])
  assert.deepEqual(parse(toToml(config)), parse(source))
})

test('config-examples covers rule examples with valid highlight segments', () => {
  const source = JSON.parse(readFileSync(new URL('../docs/rule-examples/examples.json', import.meta.url), 'utf8'))
  const examples = JSON.parse(readFileSync(new URL('../docs/theme/config-examples.json', import.meta.url), 'utf8'))
  const expectedIds = source.sections.flatMap((section) => section.rules.map(({ rule }) => rule))
  assert.deepEqual(Object.keys(examples).sort(), expectedIds.sort())
  for (const [id, entry] of Object.entries(examples)) {
    if (entry.kind === 'fix') {
      assert(Array.isArray(entry.before) && entry.before.length > 0, `${id}: before`)
      assert(Array.isArray(entry.after) && entry.after.length > 0, `${id}: after`)
    } else {
      assert.equal(entry.kind, 'report', id)
      assert(Array.isArray(entry.segments) && entry.segments.length > 0, `${id}: segments`)
    }
  }
})
