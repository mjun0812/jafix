import { useState } from 'react'
import { useLang } from '@rspress/core/runtime'
import { Badge, Link } from '@rspress/core/theme'
import { catalog } from './config-catalog.mjs'
import presetStates from './config-presets.json'
import levelStates from './config-levels.json'
import { fullwidthParen, jtfParen, jtfPreset, hasParenConflict, hasRelativeGlob, inputLines, toToml } from './config-toml.mjs'
import './ConfigBuilder.css'

const labels = {
  ja: {
    level: '校正のレベル',
    levelHint: '文の長さと文体も確認するstandardがおすすめです。AI slop対策はどのレベルにも追加できます。',
    levels: { '': '指定しない', light: 'light：表記と書き間違い', standard: 'standard：文の長さと文体（おすすめ）', strict: 'strict：助詞と冗長な表現も確認' },
    antiAiSlop: 'AI slop対策を追加する',
    antiAiSlopHint: '下書きの残り、定型句、誇張表現、箇条書きの装飾などを指摘します。',
    destination: '設定ファイルの種類',
    project: 'プロジェクト設定',
    global: '共通設定',
    root: 'プロジェクトのルートに置いてください。',
    configHome: 'XDG_CONFIG_HOMEを設定している場合は、そのディレクトリ内のjafix/config.tomlに置いてください。',
    ruleSettings: 'ルールの設定',
    rules: 'ルールを個別に指定',
    otherRules: 'presetに含まれないルール',
    ruleHint: '個別の指定は校正のレベルやpresetより優先します。指定を省いたルールには既定値や他の設定を使います。',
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
    needsOptions: '有効にするには辞書やパターンを設定ファイルに書いてください。',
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
    antiAiSlopHint: 'Report draft residue, stock phrases, exaggerated wording, and list formatting patterns.',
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

export default function ConfigBuilder() {
  const locale = useLang() === 'en' ? 'en' : 'ja'
  const text = labels[locale]
  const examplesPath = locale === 'en' ? '/en/rule-examples' : '/rule-examples'

  const [target, setTarget] = useState('project')
  const [level, setLevel] = useState('')
  const [presets, setPresets] = useState([])
  const [rules, setRules] = useState({})
  const [sentenceMax, setSentenceMax] = useState('')
  const [exclude, setExclude] = useState('')
  const [reportExclude, setReportExclude] = useState('')
  const [comments, setComments] = useState(undefined)
  const [allowlist, setAllowlist] = useState('')
  const [search, setSearch] = useState('')
  const [ruleVisibility, setRuleVisibility] = useState('all')
  const [copied, setCopied] = useState({ toml: '', status: '' })

  const query = search.trim().toLowerCase()
  const selectedPresetStates = Object.assign({}, ...Object.entries(presetStates)
    .filter(([id]) => presets.includes(id))
    .map(([, states]) => states))
  const isRuleEnabled = (rule) =>
    rules[rule.id] ?? selectedPresetStates[rule.id] ?? levelStates[level]?.[rule.id] ?? rule.enabled
  const requestedState = ruleVisibility === 'all' ? undefined : ruleVisibility === 'enabled'
  const filteredGroups = catalog[locale]
    .map((group) => ({
      ...group,
      rules: group.rules.filter((rule) =>
        (requestedState === undefined || isRuleEnabled(rule) === requestedState) &&
        `${group.title} ${rule.id} ${rule.description}`.toLowerCase().includes(query)),
    }))
    .filter((group) => group.rules.length > 0)
  const matches = filteredGroups.flatMap((group) => group.rules)
  const rulePanels = [
    ...presetOptions.map(([preset, ja, en]) => {
      const members = matches.filter((rule) => Object.hasOwn(presetStates[preset], rule.id))
      return {
        preset,
        title: locale === 'ja' ? ja : en,
        groups: members.length ? [{ id: preset, rules: members }] : [],
      }
    }),
    {
      preset: null,
      title: text.otherRules,
      groups: filteredGroups.map((group) => ({
        ...group,
        rules: group.rules.filter((rule) => !presetMembers.has(rule.id)),
      })).filter((group) => group.rules.length > 0),
    },
  ]
  const project = target === 'project'
  const filename = project ? '.jafix.toml' : 'config.toml'
  const globs = inputLines(exclude)
  const reportGlobs = inputLines(reportExclude)
  const invalidSentenceMax = rules['sentence-length'] === true && sentenceMax !== '' &&
    (!Number.isSafeInteger(sentenceMax) || sentenceMax < 0)
  const conflict = hasParenConflict(presets, rules)
  const invalidGlobalPath = !project && hasRelativeGlob([...globs, ...reportGlobs])
  const canExport = !conflict && !invalidSentenceMax && !invalidGlobalPath
  const toml = toToml({
    level,
    presets,
    rules,
    sentenceMax,
    exclude: globs,
    reportExclude: reportGlobs,
    comments,
    allowlist: inputLines(allowlist),
  })
  // コピーした後に設定を変えたら、コピーの結果を消す
  const copyStatus = canExport && copied.toml === toml ? copied.status : ''

  function setRule(id, value) {
    setRules((current) => {
      const { [id]: _, ...others } = current
      return value === undefined ? others : { ...others, [id]: value }
    })
  }

  function togglePreset(id, checked) {
    setPresets((current) => checked ? [...current, id] : current.filter((preset) => preset !== id))
  }

  function ruleChecked(rule) {
    if (rulesWithRequiredOptions.has(rule.id)) return rules[rule.id] === false
    return isRuleEnabled(rule)
  }

  function setRuleChecked(id, checked) {
    if (rulesWithRequiredOptions.has(id)) setRule(id, checked ? false : undefined)
    else setRule(id, checked)
  }

  function resetRule(id) {
    setRule(id, undefined)
    if (id === 'sentence-length') setSentenceMax('')
  }

  function chooseParens(useFullwidth) {
    setRules((current) => ({ ...current, [jtfParen]: useFullwidth, [fullwidthParen]: !useFullwidth }))
  }

  async function copyToml() {
    const content = toml
    let status = 'copied'
    try {
      await navigator.clipboard.writeText(content)
    } catch {
      status = 'copyFailed'
    }
    setCopied({ toml: content, status })
  }

  function download() {
    const url = URL.createObjectURL(new Blob([toml], { type: 'application/toml;charset=utf-8' }))
    const link = document.createElement('a')
    link.href = url
    link.download = filename
    document.body.append(link)
    link.click()
    link.remove()
    window.setTimeout(() => URL.revokeObjectURL(url), 1000)
  }

  function ruleList(panel) {
    return (
      <>
        {panel.groups.length === 0 ? <p>{text.noResults}</p> : panel.preset && <p>{text.ruleHint}</p>}
        {panel.groups.map((group) => (
          <div key={group.id} className="config-rule-group">
            {group.title && <h4>{group.title}</h4>}
            {group.rules.map((rule) => {
              const requiresOptions = rulesWithRequiredOptions.has(rule.id)
              const toggleLabel = requiresOptions ? text.disable : text.enable
              return (
                <div key={rule.id} className="config-rule">
                  <div>
                    <Link href={`${examplesPath}#${rule.anchor}`}>{rule.id}</Link>
                    <p className="config-rule-meta">
                      {rule.actions.map((action) => (
                        <Badge key={action} type={action === 'fix' ? 'tip' : 'warning'} text={text[action]} />
                      ))}
                      {rule.actions.length === 0 && <span>{rule.kind}</span>}
                      <span>{isRuleEnabled(rule) ? text.enabled : text.disabled}</span>
                    </p>
                    <p>{rule.description}</p>
                    {requiresOptions && <p>{text.needsOptions}</p>}
                  </div>
                  <div className="config-rule-controls">
                    <label className="config-check">
                      <input type="checkbox" checked={ruleChecked(rule)} aria-label={`${rule.id} ${toggleLabel}`}
                        onChange={(event) => setRuleChecked(rule.id, event.target.checked)} />
                      {toggleLabel}
                    </label>
                    {rules[rule.id] !== undefined && !requiresOptions && (
                      <button className="config-reset" type="button" aria-label={`${rule.id} ${text.reset}`}
                        onClick={() => resetRule(rule.id)}>
                        {text.reset}
                      </button>
                    )}
                  </div>
                  {rule.id === 'sentence-length' && ruleChecked(rule) && (
                    <label className="config-field config-rule-option">
                      {text.sentenceMax}
                      <input type="number" min="0" step="1" placeholder="100" value={sentenceMax}
                        aria-invalid={invalidSentenceMax}
                        onChange={(event) => {
                          const value = Number.parseFloat(event.target.value)
                          setSentenceMax(Number.isNaN(value) ? event.target.value : value)
                          setRule(rule.id, true)
                        }} />
                    </label>
                  )}
                </div>
              )
            })}
          </div>
        ))}
      </>
    )
  }

  return (
    <div className="config-builder rp-not-doc">
      <div className="config-controls">
        <fieldset className="config-section">
          <legend>{text.destination}</legend>
          <div className="config-destinations">
            {[['project', text.project, '.jafix.toml'], ['global', text.global, 'config.toml']].map(([value, label, file]) => (
              <label key={value}>
                <input name="config-target" type="radio" value={value} checked={target === value}
                  onChange={() => setTarget(value)} />
                <span>{label}<code>{file}</code></span>
              </label>
            ))}
          </div>
        </fieldset>
        <fieldset className="config-section">
          <legend>{text.level}</legend>
          <p>{text.levelHint}</p>
          <div className="config-levels">
            {Object.entries(text.levels).map(([value, label]) => (
              <label key={value} className="config-check">
                <input name="config-level" type="radio" value={value} checked={level === value}
                  onChange={() => setLevel(value)} />
                <span>{label}</span>
              </label>
            ))}
          </div>
          <label className="config-check config-anti-ai-slop">
            <input type="checkbox" checked={presets.includes(antiAiSlop)}
              onChange={(event) => togglePreset(antiAiSlop, event.target.checked)} />
            <span>{text.antiAiSlop}</span>
          </label>
          <p>{text.antiAiSlopHint}</p>
        </fieldset>

        <section className="config-section" aria-labelledby="config-rules">
          <h2 id="config-rules">{text.ruleSettings}</h2>
          <label className="config-field">
            {text.search}
            <input type="search" placeholder={text.searchPlaceholder} value={search}
              onChange={(event) => setSearch(event.target.value)} />
          </label>
          <fieldset className="config-visibility">
            <legend>{text.visibilityLabel}</legend>
            <div className="config-visibility-options">
              {Object.entries(text.visibility).map(([value, label]) => (
                <button key={value} className="config-visibility-switch" type="button" role="switch"
                  aria-checked={ruleVisibility === value}
                  onClick={() => setRuleVisibility(ruleVisibility === value ? 'all' : value)}>
                  <span className="config-switch-track" aria-hidden="true"></span>
                  <span>{label}</span>
                </button>
              ))}
            </div>
          </fieldset>
          {filteredGroups.length === 0 && <p role="status">{text.noResults}</p>}
          <div className="config-rule-panels">
            {rulePanels.map((panel) => (
              <div key={panel.preset ?? 'other'} className="config-rule-panel"
                hidden={!(panel.groups.length > 0 || (panel.preset && ruleVisibility === 'all'))}>
                {panel.preset === antiAiSlop && <h3 className="config-preset-title">{panel.title}</h3>}
                {panel.preset && panel.preset !== antiAiSlop && (
                  <label className="config-preset">
                    <input type="checkbox" checked={presets.includes(panel.preset)}
                      onChange={(event) => togglePreset(panel.preset, event.target.checked)} />
                    <span>{panel.title}<code>{panel.preset}</code></span>
                  </label>
                )}
                {panel.preset ? (
                  <details className="config-rule-details" open={query !== '' && panel.groups.length > 0}>
                    <summary aria-label={`${panel.title} ${text.rules}`}>{text.rules}</summary>
                    {ruleList(panel)}
                  </details>
                ) : (
                  <section className="config-other-rules" aria-labelledby="config-other-rules">
                    <h3 id="config-other-rules">{panel.title}</h3>
                    {ruleList(panel)}
                  </section>
                )}
              </div>
            ))}
          </div>
        </section>

        <details className="config-section config-exclusions">
          <summary>{text.exclusions}</summary>
          <p>{project ? text.projectGlobs : text.globalGlobs}</p>
          <label className="config-field">
            {text.exclude} <code>exclude</code>
            <textarea rows="3" placeholder={project ? 'generated/**' : '**/generated/**'} value={exclude}
              onChange={(event) => setExclude(event.target.value)}></textarea>
          </label>
          <label className="config-field">
            {text.reportExclude} <code>report-exclude</code>
            <textarea rows="3" placeholder={project ? 'docs/bad-examples.md' : '**/bad-examples.md'} value={reportExclude}
              onChange={(event) => setReportExclude(event.target.value)}></textarea>
          </label>
          <div className="config-field">
            <label className="config-check">
              <input type="checkbox" checked={comments ?? false} onChange={(event) => setComments(event.target.checked)} />
              <span>{text.comments} <code>comments</code></span>
            </label>
            {comments !== undefined && (
              <button className="config-reset" type="button" aria-label={`comments ${text.reset}`}
                onClick={() => setComments(undefined)}>{text.reset}</button>
            )}
          </div>
          <label className="config-field">
            {text.allowlist} <code>allowlist</code>
            <small>{text.allowlistHint}</small>
            <textarea rows="3" value={allowlist} onChange={(event) => setAllowlist(event.target.value)}></textarea>
          </label>
        </details>
      </div>

      <section className="config-output" aria-labelledby="config-preview">
        <h2 id="config-preview">{text.preview}</h2>
        <p className="config-file"><code>{filename}</code></p>
        <pre tabIndex="0"><code>{toml}</code></pre>
        {!canExport && (
          <div className="config-errors" role="alert">
            {conflict && <p>{text.conflict}</p>}
            {conflict && (
              <div className="config-resolve">
                <button type="button" onClick={() => chooseParens(false)}>{text.useHalfwidth}</button>
                <button type="button" onClick={() => chooseParens(true)}>{text.useFullwidth}</button>
              </div>
            )}
            {invalidSentenceMax && <p>{text.invalidMax}</p>}
            {invalidGlobalPath && <p>{text.invalidGlobalPath}</p>}
          </div>
        )}
        <div className="config-actions">
          <button className="config-copy" type="button" disabled={!canExport} onClick={copyToml}>{text.copy}</button>
          <button className="config-download" type="button" disabled={!canExport} onClick={download}>{text.download}</button>
        </div>
        <p className="config-copy-status" role="status">{text[copyStatus]}</p>
        {project ? <p>{text.root}</p> : (
          <>
            <p><code>~/.config/jafix/config.toml</code></p>
            <p>{text.configHome}</p>
          </>
        )}
      </section>
    </div>
  )
}
