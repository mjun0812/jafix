import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parse } from 'smol-toml'
import { fromToml, setRule, selectedPresetStates, toToml } from '../docs/theme/config-toml.mjs'

const defaults = {
  level: '', presets: {}, rules: {}, sentenceMax: '',
  exclude: [], reportExclude: [], comments: undefined, allowlist: [],
}

test('exports a level with independent anti-AI-slop checks and rule overrides', () => {
  assert.equal(toToml({
    ...defaults, level: 'standard', presets: { 'preset-anti-ai-slop': true },
    rules: { 'sentence.length': false, 'expression.draft-residue': false },
  }), 'level = "standard"\n\n[rules]\npreset-anti-ai-slop = true\n\n[rules.sentence]\nlength = false\n\n[rules.expression]\ndraft-residue = false\n')
})

test('clearing or switching the level preserves individual settings and options', () => {
  const selection = {
    ...defaults, presets: { 'preset-anti-ai-slop': true },
    rules: { 'sentence.length': true, 'sentence.repetition': false }, sentenceMax: 120,
  }
  for (const level of ['', 'light', 'standard', 'strict']) {
    const output = toToml({ ...selection, level })
    assert.equal(output.includes('level = '), level !== '')
    if (level) assert.ok(output.startsWith(`level = "${level}"\n`))
    assert.ok(output.includes('preset-anti-ai-slop = true\n'))
    assert.equal(parse(output).rules.sentence.length.max, 120)
    assert.ok(output.includes('repetition = false\n'))
  }
})

test('initial selections omit the level and anti-AI-slop preset', () => {
  assert.equal(toToml(defaults), '[rules]\n')
  assert.equal(toToml({ ...defaults, level: 'strict' }), 'level = "strict"\n\n[rules]\n')
  assert.equal(toToml({ ...defaults, presets: { 'preset-anti-ai-slop': true } }), '[rules]\npreset-anti-ai-slop = true\n')
})

test('top-level exclusions remain before the rules table', () => {
  assert.equal(toToml({ ...defaults, level: 'light', exclude: ['generated/**'], comments: true }),
    'level = "light"\nexclude = [ "generated/**" ]\n\n[rules]\n[filters]\ncomments = true\n')
})

test('preserves a bracket width preference with a preset', () => {
  const source = '[rules]\npreset-jtf-style = true\ntypography.brackets.prefer = "半角"\n'
  assert.deepEqual(parse(toToml(fromToml(source))), parse(source))
})

test('loads builder settings and preserves options while editing', () => {
  const source = `
level = "standard"
exclude = []
report-exclude = ["generated/**"]
[rules]
preset-ja-technical-writing = false
preset-anti-ai-slop = true
expression.draft-residue = false
sentence.length = { max = 80, countBy = "codepoints" }
custom.prh = { rulePaths = ["dict.yml"] }
[filters]
comments = { disablingComment = "off", enablingComment = "on" }
allowlist = { allow = ["jafix"], allowlistConfigPaths = ["allow.yml"] }
`
  const config = fromToml(source)
  assert.equal(config.level, 'standard')
  assert.equal(config.rules['custom.prh'], true)
  assert.equal(config.rules['expression.draft-residue'], false)
  assert.equal(config.sentenceMax, 80)
  assert.equal(config.comments, true)
  assert.deepEqual(config.allowlist, ['jafix'])
  assert.deepEqual(config.reportExclude, ['generated/**'])
  assert.equal(selectedPresetStates(config.presets)['sentence.length'], false)
  assert.deepEqual(parse(toToml(config)), parse(source))
  const edited = parse(toToml({ ...config, sentenceMax: 90, allowlist: ['Rust'] }))
  const expected = parse(source)
  expected.rules.sentence.length.max = 90
  expected.filters.allowlist.allow = ['Rust']
  assert.deepEqual(edited, expected)
  const cleared = parse(toToml({ ...config, rules: {}, comments: undefined }))
  assert.deepEqual({ ...cleared.rules }, config.presets)
  assert.equal(cleared.filters.comments, undefined)
})

test('explicit filter overrides and options survive a round trip', () => {
  for (const value of ['false', 'true', '{ allow = [] }']) {
    const source = `[rules]\n[filters]\ncomments = false\nallowlist = ${value}`
    assert.deepEqual(parse(toToml(fromToml(source))), parse(source))
  }
})

test('rejects malformed TOML and values that do not fit the controls', () => {
  for (const source of ['[rules', 'level = "other"', 'exclude = "docs"', 'builtin = 1',
    'rules.expression.draft-residue = 42', 'filters.comments = 1', 'filters.allowlist.allow = [1]']) {
    assert.throws(() => fromToml(source))
  }
})

test('disabling a preset keeps independent default checks active', () => {
  const states = selectedPresetStates({ 'preset-ja-spacing': false })
  assert.equal(states['typography.brackets'], true)
  assert.equal(states['typography.spacing'], true)
  assert.equal(states['typography.inline-spacing'], false)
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
