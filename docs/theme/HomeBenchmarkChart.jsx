import { useFrontmatter } from '@rspress/core/runtime'
import { checkResults } from './benchmark-results.js'

const sample = checkResults[0]
const tools = ['jafix', 'textlint']
const axisMax = 120

export default function HomeBenchmarkChart() {
  const { benchmark } = useFrontmatter().frontmatter
  return (
    <figure className="home-benchmark-chart" aria-label={`${benchmark.title} (${sample.size})`}>
      <dl>
        {tools.map((tool) => (
          <div key={tool} className={`chart-row ${tool}`}>
            <dt>{tool}</dt>
            <dd>
              <span className="time">{sample[tool]} <span className="unit">ms</span></span>
              <div className="track" aria-hidden="true">
                <div className="bar" style={{ width: `${(sample[tool] / axisMax) * 100}%` }}></div>
              </div>
            </dd>
          </div>
        ))}
      </dl>
      <div className="axis" aria-hidden="true">
        <span>0</span><span>{axisMax / 2}</span><span>{axisMax} ms</span>
      </div>
    </figure>
  )
}
