import { useFrontmatter } from '@rspress/core/runtime'
import { checkResults } from './benchmark-results.js'

const sample = checkResults[0]
const tools = ['jafix', 'textlint']
const axisMax = 120

export default function HomeBenchmarkChart() {
  const { benchmark } = useFrontmatter().frontmatter
  return (
    <figure className="home-chart" aria-label={`${benchmark.title} (${sample.size})`}>
      <div className="home-chart-card">
        <dl>
          {tools.map((tool) => (
            <div key={tool} className="home-chart-row">
              <dt>{tool}</dt>
              <dd>
                <span className="home-chart-time">{sample[tool]} <small>ms</small></span>
                <div className="home-chart-track" aria-hidden="true">
                  <div className="home-chart-bar" style={{ width: `${(sample[tool] / axisMax) * 100}%` }}></div>
                </div>
              </dd>
            </div>
          ))}
        </dl>
        <div className="home-chart-axis" aria-hidden="true">
          <span>0</span><span>{axisMax / 2}</span><span>{axisMax} ms</span>
        </div>
      </div>
    </figure>
  )
}
