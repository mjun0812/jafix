import { defineConfig } from '@rspress/core'

export default defineConfig({
  root: 'docs',
  // sitemap.xmlと言語の対応を示すlinkを、絶対URLで書くのに使う
  siteOrigin: 'https://mjunya.com',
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
    socialLinks: [{ icon: 'github', mode: 'link', content: 'https://github.com/mjun0812/jafix' }],
    locales: [
      {
        lang: 'ja',
        nav: [
          { text: 'ガイド', link: '/quick-start', activeMatch: '^/(quick-start|configuration|config-builder|hooks)' },
          { text: 'ルール一覧', link: '/rules' },
          { text: 'ベンチマーク', link: '/benchmark-vs-textlint' },
        ],
        sidebar: {
          '/': [
            {
              text: 'ガイド',
              items: [
                { text: 'クイックスタート', link: '/quick-start' },
                { text: '設定', link: '/configuration' },
                { text: '設定ファイルを作る', link: '/config-builder' },
                { text: 'hookへの登録', link: '/hooks' },
              ],
            },
            {
              text: '資料',
              items: [
                { text: 'ルール一覧', link: '/rules' },
                { text: 'ルールの例', link: '/rule-examples' },
                { text: 'ルールのオプション', link: '/rule-options' },
                { text: 'ルールの判定とtextlintとの違い', link: '/rule-behavior' },
                { text: 'CLIリファレンス', link: '/cli' },
                { text: 'ベンチマーク', link: '/benchmark-vs-textlint' },
                { text: '保守と配布', link: '/maintenance' },
              ],
            },
          ],
        },
      },
      {
        lang: 'en',
        nav: [
          { text: 'Guide', link: '/en/quick-start', activeMatch: '^/en/(quick-start|configuration|config-builder|hooks)' },
          { text: 'Rules', link: '/en/rules' },
          { text: 'Benchmark', link: '/en/benchmark-vs-textlint' },
        ],
        sidebar: {
          '/en/': [
            {
              text: 'Guide',
              items: [
                { text: 'Quick start', link: '/en/quick-start' },
                { text: 'Configuration', link: '/en/configuration' },
                { text: 'Build a configuration file', link: '/en/config-builder' },
                { text: 'Hooks', link: '/en/hooks' },
              ],
            },
            {
              text: 'Reference',
              items: [
                { text: 'Rules', link: '/en/rules' },
                { text: 'Rule examples', link: '/en/rule-examples' },
                { text: 'Rule options', link: '/en/rule-options' },
                { text: 'Rule behavior and textlint differences', link: '/en/rule-behavior' },
                { text: 'CLI reference', link: '/en/cli' },
                { text: 'Benchmark', link: '/en/benchmark-vs-textlint' },
                { text: 'Maintenance and distribution', link: '/en/maintenance' },
              ],
            },
          ],
        },
      },
    ],
  },
})
