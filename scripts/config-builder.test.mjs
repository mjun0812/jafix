import assert from 'node:assert/strict'
import { test } from 'node:test'
import { hasParenConflict, toToml } from '../docs/.vitepress/theme/config-toml.mjs'

const defaults = {
  level: '', presets: [], rules: {}, sentenceMax: '',
  exclude: [], reportExclude: [], comments: undefined, allowlist: [],
}

test('exports a level with independent anti-AI-slop checks and rule overrides', () => {
  assert.equal(toToml({
    ...defaults, level: 'standard', presets: ['preset-anti-ai-slop'],
    rules: { 'sentence-length': false, 'yomiyasu-chat-response': false },
  }), 'level = "standard"\n\n[builtin]\npreset-anti-ai-slop = true\nsentence-length = false\nyomiyasu-chat-response = false\n')
})

test('clearing or switching the level preserves individual settings and options', () => {
  const selection = {
    ...defaults, presets: ['preset-anti-ai-slop'],
    rules: { 'sentence-length': true, 'no-doubled-joshi': false }, sentenceMax: 120,
  }
  for (const level of ['', 'light', 'standard', 'strict']) {
    const output = toToml({ ...selection, level })
    assert.equal(output.includes('level = '), level !== '')
    if (level) assert.ok(output.startsWith(`level = "${level}"\n`))
    assert.ok(output.includes('preset-anti-ai-slop = true\n'))
    assert.ok(output.includes('sentence-length = { max = 120 }\n'))
    assert.ok(output.includes('no-doubled-joshi = false\n'))
  }
})

test('initial selections omit the level and anti-AI-slop preset', () => {
  assert.equal(toToml(defaults), '[builtin]\n')
  assert.equal(toToml({ ...defaults, level: 'strict' }), 'level = "strict"\n\n[builtin]\n')
  assert.equal(toToml({ ...defaults, presets: ['preset-anti-ai-slop'] }), '[builtin]\npreset-anti-ai-slop = true\n')
})

test('top-level exclusions remain before the builtin table', () => {
  assert.equal(toToml({ ...defaults, level: 'light', exclude: ['generated/**'], comments: true }),
    'level = "light"\nexclude = ["generated/**"]\n\n[builtin]\n\n[filters]\ncomments = true\n')
})

test('parenthesis checks still honor individual overrides', () => {
  assert.equal(hasParenConflict(['preset-jtf-style'], {}), true)
  assert.equal(hasParenConflict(['preset-jtf-style'], { 'fullwidth-paren': false }), false)
  assert.equal(hasParenConflict(['preset-jtf-style'], { '4.3.1.丸かっこ（）': false }), false)
})
