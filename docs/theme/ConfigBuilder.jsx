import { useRef, useState } from 'react'
import { useLang } from '@rspress/core/runtime'
import { Badge, Link } from '@rspress/core/theme'
import { catalog } from './config-catalog.mjs'
import ruleExamples from './config-examples.json'
import { setRule as updateRule, hasRelativeGlob, inputLines, fromToml, selectedPresetStates, toToml } from './config-toml.mjs'
import './ConfigBuilder.css'

const labels = {
  ja: {
    importTitle: '既存の設定を読み込む',
    importHint: 'ファイルを選ぶか、TOMLを貼り付けてください。読み込むと現在の設定を置き換えます。コメントや書式は残りません。',
    paste: '設定ファイルの内容（TOML）',
    apply: '設定を読み込む',
    imported: '設定を反映しました。',
    importError: '設定を読み込めませんでした。',
    presets: 'プリセット',
    presetHint: '用途に合わせて組み合わせられます。技術文書向けには一般文の判定も含まれます。',
    presetOptions: {
      standard: '一般文の長さ、文体、読点、語句の誤用を確認',
      technical: '技術文書の数字や句点、助詞の重複なども確認',
      'anti-ai-slop': '下書きの残りやAIが多用する表現を確認',
      readability: '修飾の長さや段落の書き出しなどを確認',
    },
    destination: '設定ファイルの種類',
    project: 'プロジェクト設定',
    global: 'グローバル設定',
    root: 'プロジェクトのルートに置いてください。',
    configHome: 'XDG_CONFIG_HOMEを設定している場合は、そのディレクトリ内のjafix/config.tomlに置いてください。',
    ruleSettings: 'ルールの設定',
    rules: 'ルールを個別に指定',
    ruleHint: '個別の指定はプリセットより優先します。指定を省いたルールには既定値や他の設定を使います。',
    search: 'ルールの検索',
    searchPlaceholder: '括弧、sentence.length など',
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
    exampleBefore: '修正前',
    exampleAfter: '修正後',
    exampleOption: (option) => `設定例: ${option}`,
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
    invalidMax: '文の長さの上限は0以上の整数で指定してください。',
    invalidGlobalPath: 'グローバル設定の除外パターンは、絶対パス、~/、**/のいずれかで始めてください。',
  },
  en: {
    importTitle: 'Load an existing configuration',
    importHint: 'Choose a file or paste TOML. Loading replaces the current settings. Comments and formatting are lost.',
    paste: 'Configuration (TOML)',
    apply: 'Load configuration',
    imported: 'Configuration loaded.',
    importError: 'Could not load configuration.',
    presets: 'Presets',
    presetHint: 'Combine presets by purpose. Technical writing includes all general writing checks.',
    presetOptions: {
      standard: 'General writing: sentence length, style, commas and word usage',
      technical: 'Technical writing: also check numbers, periods and repeated particles',
      'anti-ai-slop': 'Check draft residue and common AI expressions',
      readability: 'Check modifiers, paragraph openings and other readability features',
    },
    destination: 'Configuration file type',
    project: 'Project configuration',
    global: 'Global configuration',
    root: 'Place this file at the root of your project.',
    configHome: 'If XDG_CONFIG_HOME is set, place the file at jafix/config.toml within that directory.',
    ruleSettings: 'Rule settings',
    rules: 'Configure individual rules',
    ruleHint: 'Individual settings override presets. Rules you leave unspecified inherit their values from defaults or other settings.',
    search: 'Search rules',
    searchPlaceholder: 'e.g. parentheses, sentence.length',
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
    exampleBefore: 'Before',
    exampleAfter: 'After',
    exampleOption: (option) => `With ${option}`,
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
    invalidMax: 'Enter a whole number of 0 or more for the maximum sentence length.',
    invalidGlobalPath: 'Use absolute paths or start global exclusion patterns with ~/ or **/.',
  },
}

const rulesWithRequiredOptions = new Set(['custom.prh', 'custom.pattern'])

export default function ConfigBuilder() {
  const locale = useLang() === 'en' ? 'en' : 'ja'
  const text = labels[locale]
  const examplesPath = locale === 'en' ? '/en/rules/examples' : '/rules/examples'

  const [source, setSource] = useState('')
  const fileInput = useRef(null)
  const [importStatus, setImportStatus] = useState('')
  const [original, setOriginal] = useState({})
  const [target, setTarget] = useState('global')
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
  const presetRules = selectedPresetStates(presets)
  const isRuleEnabled = (rule) =>
    rules[rule.id] ?? rules[rule.id.split('.')[0]] ?? presetRules[rule.id] ?? rule.enabled
  const requestedState = ruleVisibility === 'all' ? undefined : ruleVisibility === 'enabled'
  const filteredGroups = catalog[locale]
    .map((group) => ({
      ...group,
      rules: group.rules.filter((rule) =>
        (requestedState === undefined || isRuleEnabled(rule) === requestedState) &&
        `${group.title} ${rule.id} ${rule.description}`.toLowerCase().includes(query)),
    }))
    .filter((group) => group.rules.length > 0)
  const project = target === 'project'
  const filename = project ? '.jafix.toml' : 'config.toml'
  const globs = inputLines(exclude)
  const reportGlobs = inputLines(reportExclude)
  const invalidSentenceMax = rules['sentence.length'] === true && sentenceMax !== '' &&
    (!Number.isSafeInteger(sentenceMax) || sentenceMax < 0)
  const invalidGlobalPath = !project && hasRelativeGlob([...globs, ...reportGlobs])
  const canExport = !invalidSentenceMax && !invalidGlobalPath
  const toml = toToml({
    original,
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

  async function readFile(event) {
    const file = event.target.files[0]
    if (!file) return
    setImportStatus('')
    try {
      setSource(await file.text())
    } catch {
      setImportStatus(text.importError)
    }
  }

  function loadConfig() {
    let config
    try {
      config = fromToml(source)
    } catch (error) {
      setImportStatus(`${text.importError} ${error.message}`)
      return
    }
    const sourceName = fileInput.current.files[0]?.name
    if (sourceName === 'config.toml') setTarget('global')
    if (sourceName === '.jafix.toml') setTarget('project')
    setOriginal(config.original)
    setPresets(config.presets)
    setRules(config.rules)
    setSentenceMax(config.sentenceMax)
    setExclude(config.exclude.join('\n'))
    setReportExclude(config.reportExclude.join('\n'))
    setComments(config.comments)
    setAllowlist(config.allowlist.join('\n'))
    setSearch('')
    setRuleVisibility('all')
    setCopied({ toml: '', status: '' })
    setImportStatus(text.imported)
  }

  function setRule(id, value) {
    setRules((current) => updateRule(current, id, value))
  }

  function toggleCategory(category, value) {
    if (category === 'sentence') setSentenceMax('')
    if (category !== 'custom' && original.rules?.[category]) {
      const { [category]: _, ...remaining } = original.rules
      setOriginal({ ...original, rules: remaining })
    }
    setRule(category, value)
  }

  function togglePreset(id, checked) {
    setPresets((current) => checked ? [...current, id] : current.filter((name) => name !== id))
  }

  function resetRule(id) {
    setRule(id, undefined)
    if (id === 'sentence.length') setSentenceMax('')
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

  function ruleList(group) {
    return (
      <div className="config-rule-group">
        {group.rules.map((rule) => {
          const requiresOptions = rulesWithRequiredOptions.has(rule.id) && typeof original.rules?.custom?.[rule.id.split('.')[1]] !== 'object'
          const toggleLabel = requiresOptions ? text.disable : text.enable
          const example = ruleExamples[rule.id]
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
                {example && (
                  <div className="config-rule-example">
                    {example.kind === 'fix' ? (
                      <div className="config-example-fix">
                        <span className="config-example-text" aria-label={text.exampleBefore}>
                          {renderExampleSegments(example.before, 'del')}
                        </span>
                        <span className="config-example-arrow" aria-hidden="true">→</span>
                        <span className="config-example-text" aria-label={text.exampleAfter}>
                          {renderExampleSegments(example.after, 'add')}
                        </span>
                      </div>
                    ) : (
                      <div className="config-example-text">
                        {renderExampleSegments(example.segments, 'del')}
                      </div>
                    )}
                    {example.option && (
                      <span className="config-example-option">{text.exampleOption(example.option)}</span>
                    )}
                  </div>
                )}
                {requiresOptions && <p>{text.needsOptions}</p>}
              </div>
              <div className="config-rule-controls">
                <label className="config-check">
                  <input type="checkbox" checked={requiresOptions ? (rules[rule.id] ?? rules.custom) === false : isRuleEnabled(rule)} aria-label={`${rule.id} ${toggleLabel}`}
                    onChange={(event) => {
                      const checked = event.target.checked
                      setRule(rule.id, requiresOptions ? (checked ? false : undefined) : checked)
                    }} />
                  {toggleLabel}
                </label>
                {rules[rule.id] !== undefined && !requiresOptions && (
                  <button className="config-reset" type="button" aria-label={`${rule.id} ${text.reset}`}
                    onClick={() => resetRule(rule.id)}>
                    {text.reset}
                  </button>
                )}
              </div>
              {rule.id === 'sentence.length' && isRuleEnabled(rule) && (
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
    )
  }

  return (
    <div className="config-builder rp-not-doc">
      <div className="config-controls">
        <details className="config-section config-import">
          <summary>{text.importTitle}</summary>
          <p>{text.importHint}</p>
          <input ref={fileInput} type="file" accept=".toml" aria-label={text.importTitle} onChange={readFile} />
          <label className="config-field">
            {text.paste}
            <textarea rows="5" spellCheck={false} value={source} onChange={(event) => {
              fileInput.current.value = ''
              setSource(event.target.value)
              setImportStatus('')
            }} />
          </label>
          <div className="config-actions">
            <button className="config-download" type="button" disabled={!source.trim()} onClick={loadConfig}>
              {text.apply}
            </button>
          </div>
          {importStatus && <p role="status">{importStatus}</p>}
        </details>
        <fieldset className="config-section">
          <legend>{text.destination}</legend>
          <div className="config-destinations">
            {[['global', text.global, 'config.toml'], ['project', text.project, '.jafix.toml']].map(([value, label, file]) => (
              <label key={value}>
                <input name="config-target" type="radio" value={value} checked={target === value}
                  onChange={() => setTarget(value)} />
                <span>{label}<code>{file}</code></span>
              </label>
            ))}
          </div>
        </fieldset>
        <fieldset className="config-section">
          <legend>{text.presets}</legend>
          <p>{text.presetHint}</p>
          {Object.entries(text.presetOptions).map(([id, label]) => (
            <label key={id} className="config-preset">
              <input type="checkbox" checked={presets.includes(id)}
                onChange={(event) => togglePreset(id, event.target.checked)} />
              <span>{label}<code>{id}</code></span>
            </label>
          ))}
          {presets.length > 0 && <p>{presets.join(' + ')}</p>}
        </fieldset>

        <section className="config-section" aria-labelledby="config-rules">
          <h2 id="config-rules">{text.ruleSettings}</h2>
          <h3>{text.rules}</h3>
          <p>{text.ruleHint}</p>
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
            {filteredGroups.map((group) => (
              <details key={group.id} className="config-rule-panel config-rule-details" open={query !== ''}>
                <summary>{group.title} ({group.category})</summary>
                <div className="config-rule-controls">
                  {group.category !== 'custom' && (
                    <button type="button" className="config-reset" onClick={() => toggleCategory(group.category, true)}>
                      {locale === 'ja' ? '分野全体を有効にする' : 'Enable category'}
                    </button>
                  )}
                  <button type="button" className="config-reset" onClick={() => toggleCategory(group.category, false)}>
                    {locale === 'ja' ? '分野全体を無効にする' : 'Disable category'}
                  </button>
                  <button type="button" className="config-reset" onClick={() => toggleCategory(group.category, undefined)}>
                    {locale === 'ja' ? '分野全体をリセット' : 'Reset category'}
                  </button>
                </div>
                {ruleList(group)}
              </details>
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

function renderExampleSegments(segments, tone) {
  return segments.map((part, index) => {
    if (typeof part === 'string') return part
    const [chunk, tag] = part
    if (tag === 'hit') return <mark key={index} className={`config-example-${tone}`}>{chunk}</mark>
    if (tag === 'space-hit') return <mark key={index} className={`config-example-${tone} config-example-space`}>{chunk}</mark>
    if (tag === 'code-hit') return <mark key={index} className={`config-example-${tone} config-example-code`}>{chunk}</mark>
    if (tag === 'code') return <span key={index} className="config-example-code">{chunk}</span>
    if (tag === 'guide') return <span key={index} className="config-example-guide">{chunk}</span>
    return chunk
  })
}
