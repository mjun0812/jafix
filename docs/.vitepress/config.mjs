import { defineConfig } from 'vitepress'

const repo = 'https://github.com/mjun0812/jafix'

export default defineConfig({
  title: 'jafix',
  srcExclude: ['adr/**'],
  // 「ルールの例」は、ルールごとの画像を100枚以上並べる
  markdown: { image: { lazyLoading: true } },
  vite: {
    build: {
      // 両テーマのルール例を個別のSVGとして配信し、表示時に読み込む。
      assetsInlineLimit: (file) =>
        file.endsWith('.svg') && file.replaceAll('\\', '/').includes('/rule-examples/') ? false : undefined,
    },
  },
  themeConfig: {
    socialLinks: [{ icon: 'github', link: repo }],
  },
  locales: {
    root: {
      label: '日本語',
      lang: 'ja',
      description: '日本語に特化した高速なtextlint',
      themeConfig: {
        nav: [
          { text: 'ガイド', link: '/quick-start', activeMatch: '^/(quick-start|configuration|config-builder|hooks)' },
          { text: 'ルール一覧', link: '/rules' },
          { text: 'ベンチマーク', link: '/benchmark-vs-textlint' },
        ],
        sidebar: [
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
              { text: '利用者の置き換え', link: '/replacements' },
              { text: 'CLIリファレンス', link: '/cli' },
              { text: 'ベンチマーク', link: '/benchmark-vs-textlint' },
              { text: '保守と配布', link: '/maintenance' },
            ],
          },
        ],
        outline: { label: '目次', level: [2, 3] },
        docFooter: { prev: '前のページ', next: '次のページ' },
        sidebarMenuLabel: 'メニュー',
        langMenuLabel: '言語を切り替える',
        skipToContentLabel: '本文に移動',
        darkModeSwitchLabel: '外観',
        lightModeSwitchTitle: 'ライトモードに切り替える',
        darkModeSwitchTitle: 'ダークモードに切り替える',
        returnToTopLabel: 'ページの先頭に戻る',
      },
    },
    en: {
      label: 'English',
      lang: 'en',
      description: 'A fast textlint for Japanese prose',
      themeConfig: {
        nav: [
          {
            text: 'Guide',
            link: '/en/quick-start',
            activeMatch: '^/en/(quick-start|configuration|config-builder|hooks)',
          },
          { text: 'Rules', link: '/en/rules' },
          { text: 'Benchmark', link: '/en/benchmark-vs-textlint' },
        ],
        sidebar: [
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
              { text: 'Custom replacements', link: '/en/replacements' },
              { text: 'CLI reference', link: '/en/cli' },
              { text: 'Benchmark', link: '/en/benchmark-vs-textlint' },
              { text: 'Maintenance and distribution', link: '/en/maintenance' },
            ],
          },
        ],
        outline: { level: [2, 3] },
      },
    },
  },
})
