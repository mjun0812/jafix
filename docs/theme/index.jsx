import { useFrontmatter } from '@rspress/core/runtime'
import { HomeLayout as BasicHomeLayout, Link } from '@rspress/core/theme-original'
import { ArrowRight, ArrowUpRight, BookOpen, ClipboardCheck, FileCode, FileDiff, ListChecks, SpellCheck, Webhook } from 'lucide-react'
import HomeBenchmark from './HomeBenchmark.jsx'
import HomeBenchmarkChart from './HomeBenchmarkChart.jsx'
import HomeTerminal from './HomeTerminal.jsx'
import './style.css'
import './home.css'
import './rule-examples.css'

export * from '@rspress/core/theme-original'

const featureIcons = [SpellCheck, Webhook, BookOpen, ClipboardCheck, FileDiff, FileCode]

export function HomeLayout() {
  const { hero, features } = useFrontmatter().frontmatter
  // index.mdとllms-full.txtに書き出すMarkdownは、既定のHomeLayoutがfrontmatterから作る
  if (import.meta.env.SSG_MD) return <BasicHomeLayout />

  const [quickStart, rules] = hero.actions
  return (
    <main className="home">
      <section className="home-intro">
        <h1>{hero.text}</h1>
        <p>{hero.tagline}</p>
        <div className="home-actions">
          <Link href={quickStart.link}>{quickStart.text}<ArrowRight /></Link>
          <Link href={rules.link}><ListChecks />{rules.text}</Link>
        </div>
      </section>
      <div className="home-stage">
        <HomeTerminal />
        <HomeBenchmarkChart />
      </div>
      <HomeBenchmark />
      <div className="home-features">
        {features.map(({ title, details, link }, index) => {
          const Icon = featureIcons[index]
          return (
            <Link key={link} href={link}>
              <Icon />
              <ArrowUpRight />
              <h2>{title}</h2>
              <p>{details}</p>
            </Link>
          )
        })}
      </div>
    </main>
  )
}
