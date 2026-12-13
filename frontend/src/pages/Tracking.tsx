import { Link, useSearchParams } from 'react-router'
import type { LabResult } from '../bindings/LabResult'
import type { Profile } from '../bindings/Profile'
import type { Progress } from '../bindings/Progress'
import type { Today } from '../bindings/Today'
import { Heading, Icon, Loading, dateLabel, formData, quantity, text, useAction, useData } from '../ui'
import { WorkoutList, workoutStatus } from './Workouts'

export function TodayPage() {
  const query = useData<Today>('/today')
  const water = useAction()
  const sleep = useAction()
  const data = query.data
  if (!data) return <Loading error={query.error} />
  const session = data.active ?? data.workouts[0]
  const localDate = new Intl.DateTimeFormat('pt-BR', { weekday: 'long', day: 'numeric', month: 'long', timeZone: 'UTC' })
  return <>
    <Heading title="Resumo do dia" subtitle={localDate.format(new Date(data.day + 'T00:00:00Z'))} />
    <section className="hero glass">
      <img src="/pista.jpg" alt="" className="hero-image" />
      <div><p className="eyebrow"><Icon name="workouts" /> Treino do dia</p>
        <h2>{data.active ? workoutStatus(data.active) : session ? 'Treino registrado' : 'Comece seu treino'}</h2>
        <Link to={session ? '/workouts/' + session.id : '/workouts'} className="primary">{data.active ? 'Abrir treino' : session ? 'Ver treino' : 'Escolher modalidade'}</Link>
      </div>
    </section>
    <div className="cards two">
      <article className="glass metric water">
        <div className="card-title"><span className="tile"><Icon name="water" /></span><h2>Hidratação</h2></div>
        <div className="metric-readout"><p className="metric-caption">Água registrada hoje</p>
          <p className="metric-value" id="water-total">{quantity(data.water_ml)} <small>ml</small></p></div>
        <div className="water-meta">{data.estimate_ml ? <>
          <div className="water-progress" aria-hidden="true"><div className="water-progress-bar" style={{ width: Math.min(100, Math.round(data.water_ml / data.estimate_ml * 100)) + '%' }} /></div>
          <p className="metric-note">Estimativa de líquidos para hoje <strong>{quantity(data.estimate_ml)} ml</strong></p>
        </> : data.underage ? <p className="metric-note">A estimativa está disponível a partir dos 18 anos.</p>
          : <p className="metric-note">Informe seu peso e data de nascimento no <Link to="/perfil" className="inline-link">Perfil</Link> para ver sua estimativa.</p>}</div>
        {water.feedback}
        <form className="compact" onSubmit={(event) => {
          const data = formData(event)
          void water.run('POST', '/water', { milliliters: Number(data.get('milliliters')) }, 'Água registrada.')
        }}>
          <label>Quantidade (ml)<input name="milliliters" type="number" min="1" defaultValue="250" required /></label>
          <button disabled={water.pending}>Adicionar</button>
        </form>
      </article>
      <article className="glass metric sleep">
        <div className="card-title"><span className="tile"><Icon name="sleep" /></span><h2>Sono</h2></div>
        <p className="metric-value" id="sleep-total">{data.sleep_minutes === null ? '—' : Math.floor(data.sleep_minutes / 60) + 'h ' + String(data.sleep_minutes % 60).padStart(2, '0') + 'min'}</p>
        {sleep.feedback}
        <form className="compact" key={data.day + ':' + data.sleep_minutes} onSubmit={(event) => {
          const data = formData(event)
          void sleep.run('POST', '/sleep', { hours: Number(data.get('hours')), minutes: Number(data.get('minutes')) }, 'Sono registrado.')
        }}>
          <label>Horas<input name="hours" type="number" min="0" max="24" defaultValue={data.sleep_minutes === null ? undefined : Math.floor(data.sleep_minutes / 60)} required /></label>
          <label>Minutos<input name="minutes" type="number" min="0" max="59" defaultValue={(data.sleep_minutes ?? 0) % 60} required /></label>
          <button disabled={sleep.pending}>Salvar</button>
        </form>
      </article>
    </div>
    {data.workouts.length > 0 && <section><h2>Sessões de hoje</h2><WorkoutList workouts={data.workouts} /></section>}
  </>
}

export function ProfilePage() {
  const query = useData<Profile>('/profile')
  const today = useData<Today>('/today')
  const action = useAction()
  if (!query.data) return <Loading error={query.error} />
  const profile = query.data
  return <><Heading title="Perfil" /><section className="glass panel" aria-label="Dados pessoais">
    {action.feedback}
    <form className="stack" onSubmit={(event) => {
      const data = formData(event)
      const fields = ['display_name', 'birth_date', 'weight_kg', 'height_cm'] as const
      const body = Object.fromEntries(fields.map((field) => [field, text(data, field) || null]))
      void action.run('PATCH', '/profile', body, 'Perfil atualizado.')
    }}>
      <div className="cards two profile-fields">
        <div className="profile-field"><label htmlFor="display_name">Nome</label><input id="display_name" name="display_name" defaultValue={profile.display_name ?? ''} autoComplete="name" /></div>
        <div className="profile-field"><label htmlFor="birth_date">Data de nascimento</label><input id="birth_date" name="birth_date" type="date" max={today.data?.day} defaultValue={profile.birth_date ?? ''} autoComplete="bday" /></div>
        <div className="profile-field"><label htmlFor="weight_kg">Peso (kg)</label><input id="weight_kg" name="weight_kg" inputMode="decimal" defaultValue={profile.weight_kg?.replace('.', ',') ?? ''} /></div>
        <div className="profile-field"><label htmlFor="height_cm">Altura (cm)</label><input id="height_cm" name="height_cm" inputMode="decimal" defaultValue={profile.height_cm?.replace('.', ',') ?? ''} /></div>
      </div>
      <div><button className="primary" disabled={action.pending}>Salvar perfil</button></div>
    </form>
  </section></>
}

export function LabsPage() {
  const query = useData<LabResult[]>('/labs')
  const today = useData<Today>('/today')
  const action = useAction()
  const groups = new Map<string, LabResult[]>()
  query.data?.forEach((row) => {
    const key = JSON.stringify([row.indicator.toLowerCase(), row.unit])
    const group = groups.get(key) ?? []
    group.push(row)
    groups.set(key, group)
  })
  return <><Heading title="Exames" /><section className="glass panel">
    <h2>Registrar resultado</h2>{action.feedback}
    <form className="stack" onSubmit={(event) => {
      const form = event.currentTarget
      const data = formData(event)
      const body = Object.fromEntries(['indicator', 'unit', 'value', 'measured_on'].map((key) => [key, text(data, key)]))
      void action.run('POST', '/labs', body, 'Resultado registrado.', () => form.reset())
    }}>
      <div className="fields"><label>Indicador<input name="indicator" required maxLength={100} /></label>
        <label>Unidade<input name="unit" required maxLength={100} /></label></div>
      <div className="fields"><label>Valor<input name="value" required inputMode="decimal" /></label>
        <label>Data da coleta<input type="date" name="measured_on" max={today.data?.day} required /></label></div>
      <button className="primary" disabled={action.pending}>Salvar resultado</button>
    </form>
  </section>
  <section><h2>Histórico de exames</h2>
    {!query.data ? <Loading error={query.error} /> : groups.size === 0 ? <p className="glass empty">Nenhum resultado registrado.</p> :
      <div className="cards two">{Array.from(groups, ([key, rows]) => <article className="glass panel" key={key}>
        <h2>{rows[0].indicator}</h2><table><thead><tr><th>Coleta</th><th>Resultado ({rows[0].unit})</th></tr></thead>
          <tbody>{rows.map((row, index) => <tr key={index}><td>{dateLabel(row.measured_on)}</td><td>{quantity(row.value)}</td></tr>)}</tbody>
        </table>
      </article>)}</div>}
  </section></>
}

export function ProgressPage() {
  const [params] = useSearchParams()
  const hydration = params.get('aba') === 'hidratacao'
  const query = useData<Progress>('/progress')
  return <><Heading title="Evolução" subtitle={hydration ? 'Hidratação' : 'Musculação'}>
    <nav className="subnav" aria-label="Tipo de evolução">
      <Link to="/evolucao" aria-current={!hydration ? 'page' : undefined}><Icon name="workouts" /> Carga</Link>
      <Link to="/evolucao?aba=hidratacao" className="water-tab" aria-current={hydration ? 'page' : undefined}><Icon name="water" /> Hidratação</Link>
    </nav>
  </Heading>
  {!query.data ? <Loading error={query.error} /> : hydration
    ? <History title="Água por dia" unit="ml" bars points={query.data.water.map((point) => [point.day, point.milliliters])} />
    : query.data.exercises.length > 0
      ? <div className="cards two">{query.data.exercises.map((exercise) => <History key={exercise.name} title={exercise.name} unit="kg" points={exercise.days.map((point) => [point.day, Number(point.weight)])} />)}</div>
      : <p className="glass empty">Finalize um treino de musculação para acompanhar suas cargas.</p>}
  </>
}

function History({ title, unit, points, bars = false }: { title: string, unit: string, points: [string, number][], bars?: boolean }) {
  if (!points.length) return <p className="glass empty">Nenhum volume de água registrado.</p>
  const values = points.map(([, value]) => value)
  const min = Math.min(...values)
  const max = Math.max(...values)
  const first = Date.parse(points[0][0])
  const last = Date.parse(points[points.length - 1][0])
  const coordinates = points.map(([day, value]) => [
    first === last ? 160 : 10 + 300 * (Date.parse(day) - first) / (last - first),
    min === max ? 45 : 80 - 70 * (value - min) / (max - min),
  ])
  return <article className="glass panel"><h2>{title}</h2>
    {bars ? <svg className="chart water-chart" viewBox={`0 0 ${points.length * 10} 100`} preserveAspectRatio="none" role="img" aria-label="Volume de água por dia">
      {values.map((value, index) => <rect key={index} x={index * 10 + 1} y={100 - value * 92 / max} width={8} height={value * 92 / max} rx={1} fill="currentColor" />)}
    </svg> : <svg className="chart" viewBox="0 0 320 90" role="img" aria-label={'Evolução da carga de ' + title}>
      <polyline points={coordinates.map((point) => point.join(',')).join(' ')} fill="none" stroke="currentColor" strokeWidth={2} />
      {coordinates.map(([x, y], index) => <circle key={index} cx={x} cy={y} r={3} fill="currentColor" />)}
    </svg>}
    <table><thead><tr><th>Data</th><th>{bars ? 'Água registrada' : 'Carga máxima'}</th></tr></thead>
      <tbody>{points.map(([day, value]) => <tr key={day}><td>{dateLabel(day)}</td><td>{quantity(value)} {unit}</td></tr>)}</tbody>
    </table>
  </article>
}
