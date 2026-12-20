import assert from 'node:assert/strict'
import { test } from 'node:test'
import { parse } from 'smol-toml'
import { fromToml, selectedPresetStates, toToml } from '../docs/theme/config-toml.mjs'

const defaults = {
  level: '', presets: {}, rules: {}, sentenceMax: '',
  exclude: [], reportExclude: [], comments: undefined, allowlist: [],
}

test('exports a level with independent anti-AI-slop checks and rule overrides', () => {
  assert.equal(toToml({
    ...defaults, level: 'standard', presets: { 'preset-anti-ai-slop': true },
    rules: { 'sentence-length': false, 'draft-residue': false },
  }), 'level = "standard"\n\n[builtin]\npreset-anti-ai-slop = true\nsentence-length = false\ndraft-residue = false\n')
})

test('clearing or switching the level preserves individual settings and options', () => {
  const selection = {
    ...defaults, presets: { 'preset-anti-ai-slop': true },
    rules: { 'sentence-length': true, 'ja-repetition': false }, sentenceMax: 120,
  }
  for (const level of ['', 'light', 'standard', 'strict']) {
    const output = toToml({ ...selection, level })
    assert.equal(output.includes('level = '), level !== '')
    if (level) assert.ok(output.startsWith(`level = "${level}"\n`))
    assert.ok(output.includes('preset-anti-ai-slop = true\n'))
    assert.equal(parse(output).builtin['sentence-length'].max, 120)
    assert.ok(output.includes('ja-repetition = false\n'))
  }
})

test('initial selections omit the level and anti-AI-slop preset', () => {
  assert.equal(toToml(defaults), '[builtin]\n')
  assert.equal(toToml({ ...defaults, level: 'strict' }), 'level = "strict"\n\n[builtin]\n')
  assert.equal(toToml({ ...defaults, presets: { 'preset-anti-ai-slop': true } }), '[builtin]\npreset-anti-ai-slop = true\n')
})

test('top-level exclusions remain before the builtin table', () => {
  assert.equal(toToml({ ...defaults, level: 'light', exclude: ['generated/**'], comments: true }),
    'level = "light"\nexclude = [ "generated/**" ]\n\n[builtin]\n[filters]\ncomments = true\n')
})

test('preserves a bracket width preference with a preset', () => {
  const source = '[builtin]\npreset-jtf-style = true\nja-brackets.prefer = "半角"\n'
  assert.deepEqual(parse(toToml(fromToml(source))), parse(source))
})

test('loads builder settings and preserves options while editing', () => {
  const source = `
level = "standard"
exclude = []
report-exclude = ["generated/**"]
[builtin]
preset-ja-technical-writing = false
preset-anti-ai-slop = true
draft-residue = false
sentence-length = { max = 80, countBy = "codepoints" }
prh = { rulePaths = ["dict.yml"] }
[filters]
comments = { disablingComment = "off", enablingComment = "on" }
allowlist = { allow = ["jafix"], allowlistConfigPaths = ["allow.yml"] }
`
  const config = fromToml(source)
  assert.equal(config.level, 'standard')
  assert.equal(config.rules.prh, true)
  assert.equal(config.rules['draft-residue'], false)
  assert.equal(config.sentenceMax, 80)
  assert.equal(config.comments, true)
  assert.deepEqual(config.allowlist, ['jafix'])
  assert.deepEqual(config.reportExclude, ['generated/**'])
  assert.equal(selectedPresetStates(config.presets)['sentence-length'], false)
  assert.deepEqual(parse(toToml(config)), parse(source))
  const edited = parse(toToml({ ...config, sentenceMax: 90, allowlist: ['Rust'] }))
  const expected = parse(source)
  expected.builtin['sentence-length'].max = 90
  expected.filters.allowlist.allow = ['Rust']
  assert.deepEqual(edited, expected)
  const cleared = parse(toToml({ ...config, rules: {}, comments: undefined }))
  assert.deepEqual({ ...cleared.builtin }, config.presets)
  assert.equal(cleared.filters.comments, undefined)
})

test('explicit filter overrides and options survive a round trip', () => {
  for (const value of ['false', 'true', '{ allow = [] }']) {
    const source = `[builtin]\n[filters]\ncomments = false\nallowlist = ${value}`
    assert.deepEqual(parse(toToml(fromToml(source))), parse(source))
  }
})

test('rejects malformed TOML and values that do not fit the controls', () => {
  for (const source of ['[builtin', 'level = "other"', 'exclude = "docs"', 'builtin = 1',
    'builtin.draft-residue = 42', 'filters.comments = 1', 'filters.allowlist.allow = [1]']) {
    assert.throws(() => fromToml(source))
  }
})

test('disabling a preset keeps independent default checks active', () => {
  const states = selectedPresetStates({ 'preset-ja-spacing': false })
  assert.equal(states['ja-brackets'], true)
  assert.equal(states['ja-spacing'], true)
  assert.equal(states['ja-inline-spacing'], false)
})
