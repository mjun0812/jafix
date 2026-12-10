import { useFrontmatter } from '@rspress/core/runtime'
import { Link } from '@rspress/core/theme'
import { checkResults } from './benchmark-results.js'

export default function HomeBenchmark() {
  const { benchmark } = useFrontmatter().frontmatter
  return (
    <section className="home-benchmark" aria-labelledby="benchmark-title">
      <h2 id="benchmark-title">{benchmark.title}</h2>
      <div className="home-benchmark-table">
        <table aria-labelledby="benchmark-title">
          <thead>
            <tr>
              <th scope="col">{benchmark.sizeLabel}</th>
              <th scope="col">jafix</th>
              <th scope="col">textlint</th>
              <th scope="col">{benchmark.ratioLabel}</th>
            </tr>
          </thead>
          <tbody>
            {checkResults.map((row) => (
              <tr key={row.size}>
                <th scope="row">{row.size}</th>
                <td className="jafix-time">{row.jafix} ms</td>
                <td>{row.textlint.toLocaleString('en-US')} ms</td>
                <td>{row.ratio}{benchmark.ratioUnit}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <Link href={benchmark.link}>{benchmark.linkText}</Link>
    </section>
  )
}
