import { defineConfig } from '@rspress/core'

export default defineConfig({
  root: 'docs',
  // sitemap.xmlと言語の対応を示すlinkを、絶対URLで書くのに使う
  siteOrigin: 'https://mjunya.com',
  llms: true,
  title: 'jafix',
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
    llmsUI: true,
    editLink: {
      docRepoBaseUrl: 'https://github.com/mjun0812/jafix/tree/main/docs',
    },
    socialLinks: [{ icon: 'github', mode: 'link', content: 'https://github.com/mjun0812/jafix' }],
    locales: [
      {
        lang: 'ja',
        nav: [
          { text: 'ガイド', link: '/getting-started/installation', activeMatch: '^/(getting-started|guides)/' },
          { text: '設定', link: '/guides/configuration', activeMatch: '^/guides/config' },
          { text: 'ルール', link: '/rules/', activeMatch: '^/rules/' },
          { text: 'リファレンス', link: '/reference/cli', activeMatch: '^/(reference|internals)/' },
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
                { text: '設定の基本', link: '/guides/configuration' },
                { text: '設定ファイルを作る', link: '/guides/config-builder' },
                { text: '除外とフィルター', link: '/guides/filters' },
                { text: 'Git差分と標準入力', link: '/guides/diff-and-stdin' },
                { text: 'AIエージェント連携', link: '/guides/agents' },
              ],
            },
            {
              text: 'ルール',
              items: [
                { text: 'ルール一覧', link: '/rules/' },
                { text: 'ルールのオプション', link: '/rules/options' },
                { text: 'ルールの例', link: '/rules/examples' },
                { text: 'ルールの判定仕様', link: '/rules/behavior' },
              ],
            },
            {
              text: 'リファレンス',
              items: [
                { text: 'CLIコマンド', link: '/reference/cli' },
                { text: '出力形式・終了コード', link: '/reference/output' },
                { text: '言語判定', link: '/reference/language' },
              ],
            },
            {
              text: 'その他・開発',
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
          { text: 'Guide', link: '/en/getting-started/installation', activeMatch: '^/en/(getting-started|guides)/' },
          { text: 'Configuration', link: '/en/guides/configuration', activeMatch: '^/en/guides/config' },
          { text: 'Rules', link: '/en/rules/', activeMatch: '^/en/rules/' },
          { text: 'Reference', link: '/en/reference/cli', activeMatch: '^/en/(reference|internals)/' },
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
                { text: 'Configuration', link: '/en/guides/configuration' },
                { text: 'Build a configuration file', link: '/en/guides/config-builder' },
                { text: 'Exclusions and filters', link: '/en/guides/filters' },
                { text: 'Git diff and standard input', link: '/en/guides/diff-and-stdin' },
                { text: 'AI agent integration', link: '/en/guides/agents' },
              ],
            },
            {
              text: 'Rules',
              items: [
                { text: 'Rules', link: '/en/rules/' },
                { text: 'Rule options', link: '/en/rules/options' },
                { text: 'Rule examples', link: '/en/rules/examples' },
                { text: 'Rule behavior', link: '/en/rules/behavior' },
              ],
            },
            {
              text: 'Reference',
              items: [
                { text: 'CLI commands', link: '/en/reference/cli' },
                { text: 'Output formats and exit codes', link: '/en/reference/output' },
                { text: 'Language detection', link: '/en/reference/language' },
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
