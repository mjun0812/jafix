import { HomeHero as BasicHomeHero, Layout as BasicLayout } from '@rspress/core/theme-original'
import HomeBenchmark from './HomeBenchmark.jsx'
import HomeBenchmarkChart from './HomeBenchmarkChart.jsx'
import './HomeBenchmark.css'
import './rule-examples.css'

// 既定のHomeLayoutは `@rspress/core/theme` からHomeHeroを読むので、ここで差し替えたものが使われる
function HomeHero(props) {
  return <BasicHomeHero {...props} image={<HomeBenchmarkChart />} />
}

function Layout() {
  return <BasicLayout afterHero={<HomeBenchmark />} />
}

export * from '@rspress/core/theme-original'
export { HomeHero, Layout }
