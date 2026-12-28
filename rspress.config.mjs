import { defineConfig } from '@rspress/core'

export default defineConfig({
  root: 'docs',
  // sitemap.xmlと言語の対応を示すlinkを、絶対URLで書くのに使う
  siteOrigin: 'https://mjunya.com',
  llms: true,
  title: 'jafix',
  icon: '/icon.svg',
  logo: '/icon.svg',
  logoText: 'jafix',
  lang: 'ja',
  locales: [
    { lang: 'ja', label: '日本語', description: '日本語に特化した高速なtextlint' },
    { lang: 'en', label: 'English', description: 'A fast textlint for Japanese prose' },
  ],
  themeDir: 'docs/theme',
  route: {
    exclude: ['adr/**', 'theme/**'],
    // 既定ではブラウザの言語のページへ移るので、READMEの英語版へのリンクを日本語の環境で開くと日本語版になる
    localeRedirect: 'never',
  },
  builderConfig: {
    // 「ルールの例」には、両テーマのSVGが約480枚ある。ページに埋め込まず個別のファイルにして、表示するときに読み込む
    output: { dataUriLimit: { svg: 0 } },
  },
  themeConfig: {
    darkMode: 'light',
    llmsUI: true,
    editLink: {
      docRepoBaseUrl: 'https://github.com/mjun0812/jafix/tree/main/docs',
    },
    socialLinks: [{ icon: 'github', mode: 'link', content: 'https://github.com/mjun0812/jafix' }],
    locales: [
      {
        lang: 'ja',
        nav: [
          { text: 'ガイド', link: '/getting-started/installation', position: 'left', activeMatch: '^/(getting-started|guides)/' },
          { text: '連携', link: '/integrations/hooks', position: 'left', activeMatch: '^/integrations/' },
          { text: 'ルール', link: '/rules/', position: 'left', activeMatch: '^/rules/' },
          { text: 'リファレンス', link: '/reference/cli', position: 'left', activeMatch: '^/(concepts|reference|internals)/' },
        ],
        sidebar: {
          '/': [
            {
              text: 'はじめに',
              items: [
                { text: 'インストール', link: '/getting-started/installation' },
                { text: 'クイックスタート', link: '/getting-started/quick-start' },
              ],
            },
            {
              text: 'ガイド',
              items: [
                { text: 'チェックと自動修正', link: '/guides/usage' },
                { text: '設定とプリセット', link: '/guides/configuration' },
                { text: '設定ファイルを作る', link: '/guides/config-builder' },
                { text: '除外とフィルター', link: '/guides/filters' },
                { text: '独自ルールを作る', link: '/guides/custom-rules' },
              ],
            },
            {
              text: '連携',
              items: [
                { text: 'PostToolUse hook', link: '/integrations/hooks' },
                { text: 'MCPサーバー', link: '/integrations/mcp' },
                { text: 'Agent Skill', link: '/integrations/skills' },
              ],
            },
            {
              text: 'ルール',
              items: [
                { text: 'ルール一覧', link: '/rules/' },
                { text: 'ルールの例', link: '/rules/examples' },
              ],
            },
            {
              text: '仕組み',
              items: [
                { text: '判定と修正の仕組み', link: '/concepts/behavior' },
                { text: '言語判定', link: '/concepts/language' },
              ],
            },
            {
              text: 'リファレンス',
              items: [
                { text: 'CLIコマンド', link: '/reference/cli' },
                { text: 'ルールのオプション', link: '/reference/rule-options' },
                { text: '設定仕様とエラー条件', link: '/reference/config' },
                { text: '出力形式と終了コード', link: '/reference/output' },
                { text: 'textlint・yomiyasuとの違い', link: '/reference/differences' },
              ],
            },
            {
              text: '開発と運用',
              items: [
                { text: 'ベンチマーク', link: '/internals/benchmark' },
                { text: '保守と配布', link: '/internals/maintenance' },
              ],
            },
          ],
        },
      },
      {
        lang: 'en',
        nav: [
          { text: 'Guide', link: '/en/getting-started/installation', position: 'left', activeMatch: '^/en/(getting-started|guides)/' },
          { text: 'Integrations', link: '/en/integrations/hooks', position: 'left', activeMatch: '^/en/integrations/' },
          { text: 'Rules', link: '/en/rules/', position: 'left', activeMatch: '^/en/rules/' },
          { text: 'Reference', link: '/en/reference/cli', position: 'left', activeMatch: '^/en/(concepts|reference|internals)/' },
        ],
        sidebar: {
          '/en/': [
            {
              text: 'Getting started',
              items: [
                { text: 'Installation', link: '/en/getting-started/installation' },
                { text: 'Quick start', link: '/en/getting-started/quick-start' },
              ],
            },
            {
              text: 'Guides',
              items: [
                { text: 'Checking and fixing', link: '/en/guides/usage' },
                { text: 'Configuration and presets', link: '/en/guides/configuration' },
                { text: 'Build a configuration file', link: '/en/guides/config-builder' },
                { text: 'Exclusions and filters', link: '/en/guides/filters' },
                { text: 'Custom rules', link: '/en/guides/custom-rules' },
              ],
            },
            {
              text: 'Integrations',
              items: [
                { text: 'PostToolUse hooks', link: '/en/integrations/hooks' },
                { text: 'MCP server', link: '/en/integrations/mcp' },
                { text: 'Agent Skill', link: '/en/integrations/skills' },
              ],
            },
            {
              text: 'Rules',
              items: [
                { text: 'Rules', link: '/en/rules/' },
                { text: 'Rule examples', link: '/en/rules/examples' },
              ],
            },
            {
              text: 'Concepts',
              items: [
                { text: 'Rule behavior', link: '/en/concepts/behavior' },
                { text: 'Language detection', link: '/en/concepts/language' },
              ],
            },
            {
              text: 'Reference',
              items: [
                { text: 'CLI commands', link: '/en/reference/cli' },
                { text: 'Rule options', link: '/en/reference/rule-options' },
                { text: 'Configuration reference', link: '/en/reference/config' },
                { text: 'Output formats and exit codes', link: '/en/reference/output' },
                { text: 'Differences from textlint', link: '/en/reference/differences' },
              ],
            },
            {
              text: 'Internals',
              items: [
                { text: 'Benchmark', link: '/en/internals/benchmark' },
                { text: 'Maintenance and distribution', link: '/en/internals/maintenance' },
              ],
            },
          ],
        },
      },
    ],
  },
})
