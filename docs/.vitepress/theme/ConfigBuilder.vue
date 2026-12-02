<script setup>
import { computed, reactive, ref, watch } from 'vue'
import { useData, withBase } from 'vitepress'
import { VPBadge } from 'vitepress/theme'
import { data as catalog } from './config-builder.data.mjs'
import presetStates from './config-presets.json'
import levelStates from './config-levels.json'
import { fullwidthParen, jtfParen, jtfPreset, hasParenConflict, hasRelativeGlob, inputLines, toToml } from './config-toml.mjs'

const labels = {
  ja: {
    level: '校正の段階',
    levelHint: '文の長さと文体も確認するstandardがおすすめです。AI slop対策は、どの段階にも追加できます。',
    levels: { '': '指定しない', light: 'light：表記と書き間違い', standard: 'standard：文の長さと文体（おすすめ）', strict: 'strict：助詞と冗長な表現も確認' },
    antiAiSlop: 'AI slop対策を追加する',
    antiAiSlopHint: '下書きの残り、チャット応答の定型句、AIが多用する語や言い回しを指摘します。',
    destination: '設定ファイルの種類',
    project: 'プロジェクト設定',
    global: '共通設定',
    root: 'プロジェクトのルートに置いてください。',
    configHome: 'XDG_CONFIG_HOMEが設定されている場合は、そのディレクトリ内のjafix/config.tomlに置いてください。',
    ruleSettings: 'ルールの設定',
    rules: 'ルールを個別に指定',
    otherRules: 'presetに含まれないルール',
    ruleHint: '個別の指定は段階とpresetより優先されます。指定しないルールは既定値や他の設定を引き継ぎます。',
    search: 'ルールの検索',
    searchPlaceholder: '括弧、sentence-length など',
    visibilityLabel: 'ルールの表示',
    visibility: { enabled: '有効のみ', disabled: '無効のみ' },
    noResults: '一致するルールがありません。',
    enable: '有効にする',
    disable: '無効にする',
    reset: '個別指定を解除',
    enabled: '有効',
    disabled: '無効',
    fix: '修正',
    report: '指摘',
    needsOptions: '有効にするには、辞書やパターンを設定ファイルに書いてください。',
    sentenceMax: '文の長さの上限',
    exclusions: '除外とfilter',
    exclude: '修正も指摘もしないファイル',
    reportExclude: '指摘だけを出さないファイル',
    projectGlobs: '設定ファイルからの相対パスを使えます。1行に1パターンを書きます。',
    globalGlobs: '絶対パスか、~/ または **/ で始まるパターンを1行ずつ書きます。',
    comments: 'HTMLコメントで範囲を除外する',
    allowlist: '修正や指摘から外すパターン',
    allowlistHint: '製品名や /v[0-9]+/i などのパターンを1行に1つ書きます。',
    preview: 'TOMLプレビュー',
    copy: '設定をコピー',
    copied: '設定をコピーしました。',
    copyFailed: '自動でコピーできませんでした。プレビュー内のTOMLを選択してコピーしてください。',
    download: 'ダウンロード',
    conflict: '現在の設定では、丸括弧を半角にするルールと全角にするルールが両方有効です。',
    useHalfwidth: '半角括弧を使う',
    useFullwidth: '全角括弧を使う',
    invalidMax: '文の長さの上限は0以上の整数で指定してください。',
    invalidGlobalPath: '共通設定の除外パターンは、絶対パス、~/、**/のいずれかで始めてください。',
  },
  en: {
    level: 'Proofreading level',
    levelHint: 'We recommend standard to check sentence length and writing style. Add anti-AI-slop checks to any level.',
    levels: { '': 'Unspecified', light: 'light: notation and typos', standard: 'standard: sentence length and style (recommended)', strict: 'strict: also particles and redundant expressions' },
    antiAiSlop: 'Add anti-AI-slop checks',
    antiAiSlopHint: 'Report draft residue, stock chat responses, and words and phrases common in AI writing.',
    destination: 'Configuration file type',
    project: 'Project configuration',
    global: 'Global configuration',
    root: 'Place this file at the root of your project.',
    configHome: 'If XDG_CONFIG_HOME is set, place the file at jafix/config.toml within that directory.',
    ruleSettings: 'Rule settings',
    rules: 'Configure individual rules',
    otherRules: 'Rules outside presets',
    ruleHint: 'Individual settings override the level and presets. Rules you leave unspecified inherit their values from defaults or other settings.',
    search: 'Search rules',
    searchPlaceholder: 'e.g. parentheses, sentence-length',
    visibilityLabel: 'Show rules',
    visibility: { enabled: 'Enabled only', disabled: 'Disabled only' },
    noResults: 'No rules match your search.',
    enable: 'Enable',
    disable: 'Disable',
    reset: 'Clear override',
    enabled: 'Enabled',
    disabled: 'Disabled',
    fix: 'Fix',
    report: 'Report',
    needsOptions: 'To enable this rule, add its dictionary or patterns to the configuration file.',
    sentenceMax: 'Maximum sentence length',
    exclusions: 'Exclusions and filters',
    exclude: 'Files to skip for fixes and findings',
    reportExclude: 'Files to skip for findings only',
    projectGlobs: 'Enter one pattern per line. Relative paths start from the configuration file’s directory.',
    globalGlobs: 'Enter one absolute path or pattern starting with ~/ or **/ per line.',
    comments: 'Exclude ranges marked by HTML comments',
    allowlist: 'Patterns to exclude from fixes and findings',
    allowlistHint: 'Enter one pattern per line, such as a product name or /v[0-9]+/i.',
    preview: 'TOML preview',
    copy: 'Copy configuration',
    copied: 'Configuration copied.',
    copyFailed: 'Automatic copying failed. Select the TOML in the preview and copy it manually.',
    download: 'Download',
    conflict: 'One enabled rule requires half-width parentheses, and another requires full-width parentheses.',
    useHalfwidth: 'Use half-width parentheses',
    useFullwidth: 'Use full-width parentheses',
    invalidMax: 'Enter a whole number of 0 or more for the maximum sentence length.',
    invalidGlobalPath: 'Use absolute paths or start global exclusion patterns with ~/ or **/.',
  },
}

const antiAiSlop = 'preset-anti-ai-slop'
const presetOptions = [
  [antiAiSlop, 'AI slop対策', 'Anti-AI-slop checks'],
  ['preset-ja-technical-writing', '日本語の技術文書', 'Japanese technical writing'],
  ['@textlint-ja/preset-ai-writing', 'AIが多用する書き方', 'Patterns common in AI writing'],
  ['preset-ai-words-ja', 'AIが多用する語', 'Words common in AI writing'],
  ['preset-ja-spacing', '空白の書き方', 'Japanese spacing'],
  [jtfPreset, '日本語標準スタイルガイド', 'Japanese translation style guide'],
]
const presetMembers = new Set(Object.values(presetStates).flatMap(Object.keys))
const rulesWithRequiredOptions = new Set(['prh', '@textlint-rule/pattern'])
const { lang } = useData()
const locale = computed(() => lang.value === 'en' ? 'en' : 'ja')
const text = computed(() => labels[locale.value])
const examplesPath = computed(() => withBase(locale.value === 'en' ? '/en/rule-examples' : '/rule-examples'))

const target = ref('project')
const level = ref('')
const presets = ref([])
const rules = reactive({})
const sentenceMax = ref('')
const exclude = ref('')
const reportExclude = ref('')
const comments = ref(undefined)
const allowlist = ref('')
const search = ref('')
const ruleVisibility = ref('all')
const copyStatus = ref('')

const query = computed(() => search.value.trim().toLowerCase())
const selectedPresetStates = computed(() => Object.assign({}, ...Object.entries(presetStates)
  .filter(([id]) => presets.value.includes(id))
  .map(([, states]) => states)))
const filteredGroups = computed(() => {
  const requestedState = ruleVisibility.value === 'all' ? undefined : ruleVisibility.value === 'enabled'
  return catalog[locale.value]
    .map((group) => ({
      ...group,
      rules: group.rules.filter((rule) =>
        (requestedState === undefined || isRuleEnabled(rule) === requestedState) &&
        `${group.title} ${rule.id} ${rule.description}`.toLowerCase().includes(query.value)),
    }))
    .filter((group) => group.rules.length > 0)
})

function isRuleEnabled(rule) {
  return rules[rule.id] ?? selectedPresetStates.value[rule.id] ?? levelStates[level.value]?.[rule.id] ?? rule.enabled
}

const rulePanels = computed(() => {
  const groups = filteredGroups.value
  const matches = groups.flatMap((group) => group.rules)
  const panels = presetOptions.map(([preset, ja, en]) => {
    const states = presetStates[preset]
    const members = matches.filter((rule) => Object.hasOwn(states, rule.id))
    return {
      preset,
      title: locale.value === 'ja' ? ja : en,
      groups: members.length ? [{ id: preset, rules: members }] : [],
    }
  })
  panels.push({
    preset: null,
    title: text.value.otherRules,
    groups: groups.map((group) => ({
      ...group,
      rules: group.rules.filter((rule) => !presetMembers.has(rule.id)),
    })).filter((group) => group.rules.length > 0),
  })
  return panels
})
const project = computed(() => target.value === 'project')
const filename = computed(() => project.value ? '.jafix.toml' : 'config.toml')
const globs = computed(() => inputLines(exclude.value))
const reportGlobs = computed(() => inputLines(reportExclude.value))
const showSentenceMax = computed(() => rules['sentence-length'] === true)
const invalidSentenceMax = computed(() => showSentenceMax.value && sentenceMax.value !== '' &&
  (!Number.isSafeInteger(sentenceMax.value) || sentenceMax.value < 0))
const conflict = computed(() => hasParenConflict(presets.value, rules))
const invalidGlobalPath = computed(() => !project.value && hasRelativeGlob([...globs.value, ...reportGlobs.value]))
const canExport = computed(() => !conflict.value && !invalidSentenceMax.value && !invalidGlobalPath.value)
const toml = computed(() => toToml({
  level: level.value,
  presets: presets.value,
  rules,
  sentenceMax: sentenceMax.value,
  exclude: globs.value,
  reportExclude: reportGlobs.value,
  comments: comments.value,
  allowlist: inputLines(allowlist.value),
}))
watch([toml, canExport], () => { copyStatus.value = '' })

function ruleChecked(rule) {
  if (rulesWithRequiredOptions.has(rule.id)) return rules[rule.id] === false
  return isRuleEnabled(rule)
}

function setRuleChecked(id, checked) {
  if (rulesWithRequiredOptions.has(id)) {
    if (checked) rules[id] = false
    else delete rules[id]
    return
  }
  rules[id] = checked
}

function resetRule(id) {
  delete rules[id]
  if (id === 'sentence-length') sentenceMax.value = ''
}

function chooseParens(useFullwidth) {
  rules[jtfParen] = useFullwidth
  rules[fullwidthParen] = !useFullwidth
}

async function copyToml() {
  const content = toml.value
  let status = 'copied'
  try {
    await navigator.clipboard.writeText(content)
  } catch {
    status = 'copyFailed'
  }
  if (canExport.value && toml.value === content) copyStatus.value = status
}

function download() {
  const url = URL.createObjectURL(new Blob([toml.value], { type: 'application/toml;charset=utf-8' }))
  const link = document.createElement('a')
  link.href = url
  link.download = filename.value
  document.body.append(link)
  link.click()
  link.remove()
  window.setTimeout(() => URL.revokeObjectURL(url), 1000)
}
</script>

<template>
  <div class="config-builder">
    <div class="config-controls">
      <fieldset class="config-section">
        <legend>{{ text.level }}</legend>
        <p>{{ text.levelHint }}</p>
        <div class="config-levels">
          <label v-for="(label, value) in text.levels" :key="value" class="config-check">
            <input v-model="level" name="config-level" type="radio" :value="value" />
            <span>{{ label }}</span>
          </label>
        </div>
        <label class="config-check config-anti-ai-slop">
          <input v-model="presets" type="checkbox" :value="antiAiSlop" />
          <span>{{ text.antiAiSlop }}</span>
        </label>
        <p>{{ text.antiAiSlopHint }}</p>
      </fieldset>
      <fieldset class="config-section">
        <legend>{{ text.destination }}</legend>
        <div class="config-destinations">
          <label>
            <input v-model="target" name="config-target" type="radio" value="project" />
            <span>{{ text.project }}<code>.jafix.toml</code></span>
          </label>
          <label>
            <input v-model="target" name="config-target" type="radio" value="global" />
            <span>{{ text.global }}<code>config.toml</code></span>
          </label>
        </div>
      </fieldset>

      <section class="config-section" aria-labelledby="config-rules">
        <h2 id="config-rules">{{ text.ruleSettings }}</h2>
        <label class="config-field">
          {{ text.search }}
          <input v-model="search" type="search" :placeholder="text.searchPlaceholder" />
        </label>
        <fieldset class="config-visibility">
          <legend>{{ text.visibilityLabel }}</legend>
          <div class="config-visibility-options">
            <button v-for="(label, value) in text.visibility" :key="value" class="config-visibility-switch"
              type="button" role="switch" :aria-checked="ruleVisibility === value"
              @click="ruleVisibility = ruleVisibility === value ? 'all' : value">
              <span class="config-switch-track" aria-hidden="true"></span>
              <span>{{ label }}</span>
            </button>
          </div>
        </fieldset>
        <p v-if="filteredGroups.length === 0" role="status">{{ text.noResults }}</p>
        <div class="config-rule-panels">
          <div v-for="panel in rulePanels" :key="panel.preset ?? 'other'"
            v-show="panel.groups.length > 0 || (panel.preset && ruleVisibility === 'all')" class="config-rule-panel">
            <h3 v-if="panel.preset === antiAiSlop" class="config-preset-title">{{ panel.title }}</h3>
            <label v-else-if="panel.preset" class="config-preset">
              <input v-model="presets" type="checkbox" :value="panel.preset" />
              <span>{{ panel.title }}<code>{{ panel.preset }}</code></span>
            </label>
            <component :is="panel.preset ? 'details' : 'section'"
              :class="panel.preset ? 'config-rule-details' : 'config-other-rules'"
              :open="panel.preset ? query !== '' && panel.groups.length > 0 : undefined"
              :aria-labelledby="panel.preset ? undefined : 'config-other-rules'">
              <summary v-if="panel.preset" :aria-label="`${panel.title} ${text.rules}`">
                {{ text.rules }}
              </summary>
              <h3 v-else id="config-other-rules">{{ panel.title }}</h3>
              <p v-if="panel.groups.length === 0">{{ text.noResults }}</p>
              <p v-else-if="panel.preset">{{ text.ruleHint }}</p>
              <div v-for="group in panel.groups" :key="group.id" class="config-rule-group">
                <h4 v-if="group.title">{{ group.title }}</h4>
                <div v-for="rule in group.rules" :key="rule.id" class="config-rule">
                  <div>
                    <a :href="`${examplesPath}#${rule.anchor}`">{{ rule.id }}</a>
                    <p class="config-rule-meta">
                      <VPBadge v-for="action in rule.actions" :key="action"
                        :type="action === 'fix' ? 'tip' : 'warning'" :text="text[action]" />
                      <span v-if="rule.actions.length === 0">{{ rule.kind }}</span>
                      <span>{{ isRuleEnabled(rule) ? text.enabled : text.disabled }}</span>
                    </p>
                    <p>{{ rule.description }}</p>
                    <p v-if="rulesWithRequiredOptions.has(rule.id)">{{ text.needsOptions }}</p>
                  </div>
                  <div class="config-rule-controls">
                    <label class="config-check">
                      <input type="checkbox" :checked="ruleChecked(rule)"
                        :aria-label="`${rule.id} ${rulesWithRequiredOptions.has(rule.id) ? text.disable : text.enable}`"
                        @change="setRuleChecked(rule.id, $event.target.checked)" />
                      {{ rulesWithRequiredOptions.has(rule.id) ? text.disable : text.enable }}
                    </label>
                    <button v-if="rules[rule.id] !== undefined && !rulesWithRequiredOptions.has(rule.id)"
                      class="config-reset" type="button" :aria-label="`${rule.id} ${text.reset}`" @click="resetRule(rule.id)">
                      {{ text.reset }}
                    </button>
                  </div>
                  <label v-if="rule.id === 'sentence-length' && ruleChecked(rule)" class="config-field config-rule-option">
                    {{ text.sentenceMax }}
                    <input v-model.number="sentenceMax" type="number" min="0" step="1" placeholder="100"
                      :aria-invalid="invalidSentenceMax" @input="rules[rule.id] = true" />
                  </label>
                </div>
              </div>
            </component>
          </div>
        </div>
      </section>

      <details class="config-section config-exclusions">
        <summary>{{ text.exclusions }}</summary>
        <p>{{ project ? text.projectGlobs : text.globalGlobs }}</p>
        <label class="config-field">
          {{ text.exclude }} <code>exclude</code>
          <textarea v-model="exclude" rows="3" :placeholder="project ? 'generated/**' : '**/generated/**'"></textarea>
        </label>
        <label class="config-field">
          {{ text.reportExclude }} <code>report-exclude</code>
          <textarea v-model="reportExclude" rows="3" :placeholder="project ? 'docs/bad-examples.md' : '**/bad-examples.md'"></textarea>
        </label>
        <div class="config-field">
          <label class="config-check">
            <input type="checkbox" :checked="comments ?? false" @change="comments = $event.target.checked" />
            <span>{{ text.comments }} <code>comments</code></span>
          </label>
          <button v-if="comments !== undefined" class="config-reset" type="button"
            :aria-label="`comments ${text.reset}`" @click="comments = undefined">{{ text.reset }}</button>
        </div>
        <label class="config-field">
          {{ text.allowlist }} <code>allowlist</code>
          <small>{{ text.allowlistHint }}</small>
          <textarea v-model="allowlist" rows="3"></textarea>
        </label>
      </details>
    </div>

    <section class="config-output" aria-labelledby="config-preview">
      <h2 id="config-preview">{{ text.preview }}</h2>
      <p class="config-file"><code>{{ filename }}</code></p>
      <pre tabindex="0"><code>{{ toml }}</code></pre>
      <div v-if="!canExport" class="config-errors" role="alert">
        <p v-if="conflict">{{ text.conflict }}</p>
        <div v-if="conflict" class="config-resolve">
          <button type="button" @click="chooseParens(false)">{{ text.useHalfwidth }}</button>
          <button type="button" @click="chooseParens(true)">{{ text.useFullwidth }}</button>
        </div>
        <p v-if="invalidSentenceMax">{{ text.invalidMax }}</p>
        <p v-if="invalidGlobalPath">{{ text.invalidGlobalPath }}</p>
      </div>
      <div class="config-actions">
        <button class="config-copy" type="button" :disabled="!canExport" @click="copyToml">{{ text.copy }}</button>
        <button class="config-download" type="button" :disabled="!canExport" @click="download">{{ text.download }}</button>
      </div>
      <p class="config-copy-status" role="status">{{ text[copyStatus] }}</p>
      <p v-if="project">{{ text.root }}</p>
      <template v-else>
        <p><code>~/.config/jafix/config.toml</code></p>
        <p>{{ text.configHome }}</p>
      </template>
    </section>
  </div>
</template>

<style scoped>
.config-builder {
  display: grid;
  gap: 20px;
  align-items: start;
  margin: 24px 0;
}

@media (min-width: 960px) {
  .config-builder {
    grid-template-columns: minmax(0, 1.35fr) minmax(0, 1fr);
  }

  .config-output {
    position: sticky;
    top: calc(var(--vp-nav-height) + 24px);
  }
}

.config-controls, .config-destinations, .config-field {
  display: grid;
  gap: 12px;
  min-width: 0;
}

.config-levels {
  display: grid;
  gap: 8px;
  margin: 12px 0;
  font-size: 14px;
}

.config-anti-ai-slop {
  margin-top: 16px;
  font-size: 14px;
}

.config-preset-title {
  margin: 0;
  font-size: 16px;
}

.config-section, .config-output {
  min-width: 0;
  margin: 0;
  padding: 18px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 12px;
}

.config-section legend, .config-section h2, .config-output h2, .config-exclusions > summary {
  margin: 0;
  padding: 0;
  border: 0;
  font-size: 17px;
  font-weight: 650;
  line-height: 1.5;
}

.config-section legend {
  padding-inline: 6px;
}

.config-destinations {
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

.config-destinations label, .config-preset {
  display: flex;
  align-items: baseline;
  gap: 8px;
  cursor: pointer;
}

.config-destinations label, .config-resolve button {
  padding: 8px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 8px;
}

.config-destinations label:has(:checked) {
  border-color: var(--vp-c-brand-1);
  background: var(--vp-c-brand-soft);
}

.config-destinations code, .config-preset code {
  display: block;
  width: fit-content;
  font-size: 12px;
  overflow-wrap: anywhere;
}

.config-rule-panels {
  margin-top: 14px;
}

.config-visibility {
  min-width: 0;
  margin: 12px 0 0;
  padding: 0;
  border: 0;
}

.config-section .config-visibility legend {
  margin: 0 0 4px;
  padding: 0;
  font-size: 14px;
  font-weight: 400;
}

.config-visibility-options {
  display: flex;
  flex-wrap: wrap;
  gap: 4px 14px;
}

.config-visibility-switch {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 28px;
  font-size: 13px;
  cursor: pointer;
}

.config-switch-track {
  display: flex;
  align-items: center;
  width: 36px;
  height: 20px;
  padding: 2px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 10px;
  background: var(--vp-c-default-soft);
}

.config-switch-track::before {
  content: '';
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: var(--vp-c-text-2);
}

.config-visibility-switch[aria-checked='true'] .config-switch-track {
  border-color: var(--vp-button-brand-bg);
  background: var(--vp-button-brand-bg);
}

.config-visibility-switch[aria-checked='true'] .config-switch-track::before {
  transform: translateX(16px);
  background: var(--vp-button-brand-text);
}

@media (prefers-reduced-motion: no-preference) {
  .config-switch-track::before {
    transition: transform 0.15s ease;
  }
}

.config-rule-panel + .config-rule-panel {
  margin-top: 12px;
  padding-top: 12px;
  border-top: 1px solid var(--vp-c-divider);
}

.config-preset + .config-rule-details {
  margin: 6px 0 0 22px;
}

.config-rule-details > summary {
  font-size: 14px;
  font-weight: 600;
}

.config-builder input[type='radio'], .config-builder input[type='checkbox'] {
  accent-color: var(--vp-c-brand-1);
}

.config-builder :is(input[type='search'], input[type='number'], textarea) {
  min-width: 0;
  padding: 6px 8px;
  border: 1px solid var(--vp-c-divider);
  border-radius: 6px;
  background: var(--vp-c-bg);
  color: var(--vp-c-text-1);
}

.config-builder :is(input[type='radio'], input[type='checkbox']) {
  appearance: auto;
}

.config-builder :is(input, textarea, summary, button, pre):focus-visible {
  outline: 2px solid var(--vp-c-brand-1);
  outline-offset: 2px;
}

.config-builder p, .config-rule-meta, .config-field small {
  margin: 6px 0;
  color: var(--vp-c-text-2);
  font-size: 13px;
  line-height: 1.55;
}

.config-rule-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 6px;
}

.config-rule-meta :deep(.VPBadge) {
  margin: 0;
  padding: 0 6px;
  line-height: 18px;
  transform: none;
}

.config-field {
  gap: 4px;
  margin-top: 12px;
  font-size: 14px;
}

.config-field code {
  justify-self: start;
}

.config-field textarea {
  resize: vertical;
  font-family: var(--vp-font-family-mono);
}

.config-section summary {
  cursor: pointer;
}

.config-other-rules > h3 {
  margin: 0;
  font-size: 16px;
}

.config-rule-group h4 {
  margin: 14px 0 0;
  font-size: 14px;
}

.config-rule {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: start;
  gap: 8px;
  padding-top: 10px;
}

.config-rule + .config-rule {
  border-top: 1px solid var(--vp-c-divider);
}

.config-rule a {
  font-family: var(--vp-font-family-mono);
  font-size: 13px;
  overflow-wrap: anywhere;
}

.config-rule-controls {
  display: grid;
  justify-items: end;
  gap: 5px;
  font-size: 13px;
}

.config-check {
  display: flex;
  align-items: baseline;
  gap: 5px;
  cursor: pointer;
}

.config-check input {
  flex-shrink: 0;
}

.config-reset {
  justify-self: start;
  color: var(--vp-c-brand-1);
  font-size: 12px;
  text-decoration: underline;
}

.config-rule-option {
  grid-column: 1 / -1;
  justify-items: start;
  margin: 0 0 10px;
}

.config-rule-option input {
  max-width: 9rem;
}

.config-output {
  background: var(--vp-c-bg-soft);
}

.config-output pre {
  max-height: 43vh;
  margin: 12px 0;
  padding: 12px;
  overflow: auto;
  border-radius: 8px;
  background: var(--vp-c-bg);
  font-size: 13px;
}

.config-output pre code {
  padding: 0;
  background: none;
}

.config-errors {
  margin: 12px 0;
  padding: 8px;
  border-radius: 8px;
  background: var(--vp-c-warning-soft);
}

.config-resolve {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  font-size: 13px;
}

.config-resolve button {
  background: var(--vp-c-bg);
}

.config-resolve button:hover {
  border-color: var(--vp-c-brand-1);
}

.config-actions {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 8rem), 1fr));
  gap: 8px;
}

.config-actions button {
  padding: 8px 14px;
  border-radius: 8px;
  font-weight: 650;
}

.config-copy {
  border: 1px solid var(--vp-c-divider);
  background: var(--vp-c-bg);
}

.config-copy:hover:not(:disabled) {
  border-color: var(--vp-c-brand-1);
}

.config-copy-status:empty {
  margin: 0;
}

.config-download {
  background: var(--vp-button-brand-bg);
  color: var(--vp-button-brand-text);
}

.config-download:hover:not(:disabled) {
  background: var(--vp-button-brand-hover-bg);
}

.config-actions button:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>
