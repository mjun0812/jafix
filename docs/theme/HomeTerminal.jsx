import { useFrontmatter } from '@rspress/core/runtime'

// `jafix lang README.md` の実際の出力。languageは行の左の縦棒、textは背景色の付く本文を表す
const lines = [
  { language: 'ja', text: '# jafix' },
  { language: 'ja' },
  { language: 'ja', text: '日本語の文章をチェックし、直せる箇所を自動で修正します。' },
  {},
  { language: 'other', text: 'Fast linter for Japanese prose, written in Rust.' },
  {},
  { language: 'ja', text: '## 使い方' },
  { language: 'ja' },
  { language: 'ja', text: 'ファイルを渡すと、指摘を1行ずつ表示します。' },
  {},
  { language: 'other', text: 'Run `jafix fix` to apply every available fix.' },
]

export default function HomeTerminal() {
  const { terminal } = useFrontmatter().frontmatter
  return (
    <div className="home-terminal" role="img" aria-label={terminal.alt}>
      <div className="home-terminal-bar"><i /><i /><i /></div>
      <pre>
        <div><span className="dim">$</span> jafix lang README.md</div>
        <div>
          README.md (ja){'  '}
          <mark className="ja"> ja </mark> <mark className="other"> other </mark> <mark className="unknown"> unknown </mark>
          {' '}<span className="dim">(無色: 本文外)</span>
        </div>
        {lines.map(({ language, text }, index) => (
          <div key={index}>
            <span className="dim">{String(index + 1).padStart(2)} │</span>
            <span className={`bar ${language ?? ''}`}>{language ? '▌' : ' '}</span>
            {' '}
            {text && <mark className={language}>{text}</mark>}
          </div>
        ))}
      </pre>
    </div>
  )
}
