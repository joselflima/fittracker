import { useEffect, useRef, useState } from 'react'
import { Link, useNavigate, useParams } from 'react-router'
import type { LiftingSet } from '../bindings/LiftingSet'
import type { Routine } from '../bindings/Routine'
import type { Workout } from '../bindings/Workout'
import type { WorkoutDetails } from '../bindings/WorkoutDetails'
import { Heading, Icon, Loading, NotFound, clock, dateTime, formData, quantity, text, useAction, useData } from '../ui'

const names = { strength: 'Musculação', running: 'Corrida' }
const weekdays = ['Domingo', 'Segunda-feira', 'Terça-feira', 'Quarta-feira', 'Quinta-feira', 'Sexta-feira', 'Sábado']
const weekOrder = [1, 2, 3, 4, 5, 6, 0]

export function workoutStatus(workout: Workout) {
  return workout.finished_at ? 'Finalizado' : workout.paused_at ? 'Pausado' : 'Em andamento'
}

function WorkoutNavigation({ routine = false }: { routine?: boolean }) {
  return <nav className="subnav" aria-label="Treinos">
    <Link to="/workouts" aria-current={!routine ? 'page' : undefined}><Icon name="workouts" /> Sessões</Link>
    <Link to="/rotina-semanal" aria-current={routine ? 'page' : undefined}><Icon name="calendar" /> Rotina semanal</Link>
  </nav>
}

export function WorkoutList({ workouts }: { workouts: Workout[] }) {
  return <div className="stack">{workouts.map((workout) => <Link key={workout.id} to={'/workouts/' + workout.id} className="glass history-row">
    <span className="tile"><Icon name={workout.kind === 'running' ? 'clock' : 'workouts'} /></span>
    <span><strong>{names[workout.kind]}</strong><small>{dateTime(workout.started_at)}</small></span>
    <span className="muted">{workoutStatus(workout)}</span>
  </Link>)}</div>
}

export function WorkoutsPage() {
  const query = useData<Workout[]>('/workouts')
  const action = useAction()
  const navigate = useNavigate()
  const active = query.data?.find((workout) => !workout.finished_at)
  return <><Heading title="Treinos"><WorkoutNavigation /></Heading>{action.feedback}
    {!query.data ? <Loading error={query.error} /> : <>
      {active ? <section className="glass panel"><p className="eyebrow"><i /> {workoutStatus(active)}</p><h2>{names[active.kind]}</h2>
        <Link to={'/workouts/' + active.id} className="primary">Abrir treino</Link>
      </section> : <><h2>Iniciar sessão</h2><div className="cards two">
        {(['strength', 'running'] as const).map((kind) => <article className="glass panel" key={kind}>
          <div className="card-title"><span className="tile"><Icon name={kind === 'running' ? 'clock' : 'workouts'} /></span><h2>{names[kind]}</h2></div>
          <p className="muted">{kind === 'running' ? 'Tempo, distância e pace.' : 'Exercícios, séries e cargas.'}</p>
          <button className="primary" disabled={action.pending} onClick={() => void action.run<Workout>('POST', '/workouts', { kind }, undefined, (workout) => { void navigate('/workouts/' + workout.id) })}>Iniciar {names[kind].toLowerCase()}</button>
        </article>)}</div></>}
      <section><h2>Histórico de treinos</h2>{query.data.length ? <WorkoutList workouts={query.data} /> : <p className="glass empty">Seus treinos aparecerão aqui ao iniciar a primeira sessão.</p>}</section>
    </>}
  </>
}

export function WorkoutPage() {
  const { id } = useParams()
  const path = '/workouts/' + id
  const query = useData<WorkoutDetails>(path)
  const navigate = useNavigate()
  const action = useAction()
  const data = query.data
  if (!data) return <Loading error={query.error} />
  const { workout, sets } = data
  return <>
    <Heading title={names[workout.kind]} subtitle={dateTime(workout.started_at)} />
    {action.feedback}
    <section className="glass timer timer-compact panel">
      <div className="card-title"><Icon name="clock" /><h2>Cronômetro</h2></div>
      <p className="eyebrow">{workoutStatus(workout)}</p><Timer workout={workout} />
      {!workout.finished_at && <div className="workout-actions">
        <button disabled={action.pending} onClick={() => void action.run('PATCH', path + (workout.paused_at ? '/resume' : '/pause'))}>{workout.paused_at ? 'Retomar' : 'Pausar'}</button>
        <button className="quiet" disabled={action.pending} onClick={() => {
          if (window.confirm('Cancelar treino?')) void action.run('DELETE', path, undefined, undefined, () => { void navigate('/workouts') })
        }}>Cancelar treino</button>
      </div>}
    </section>
    {workout.kind === 'running' ? <section className="glass panel">
      {workout.finished_at ? <><h2>Resultado da corrida</h2><p className="result">{quantity(workout.distance_km ?? '0')} km · {clock(workout.run_duration ?? 0)} · {clock(workout.pace_seconds ?? 0)} /km</p></> :
        <><h2>Finalizar corrida</h2><form className="stack" onSubmit={(event) => {
          const data = formData(event)
          void action.run('PATCH', path + '/finish', {
            distance_km: text(data, 'distance_km'), run_minutes: text(data, 'run_minutes') === '' ? null : Number(data.get('run_minutes')),
            run_seconds: text(data, 'run_seconds') === '' ? null : Number(data.get('run_seconds')),
          }, 'Treino finalizado.')
        }}>
          <label>Distância (km)<input name="distance_km" inputMode="decimal" required /></label>
          <p className="muted">Para usar o cronômetro, deixe o tempo em branco. O pace será calculado em min/km.</p>
          <div className="fields"><label>Minutos<input name="run_minutes" type="number" min="0" /></label>
            <label>Segundos<input name="run_seconds" type="number" min="0" max="59" /></label></div>
          <button className="primary" disabled={action.pending}>Finalizar corrida</button>
        </form></>}
    </section> : <Strength workout={workout} sets={sets} />}
  </>
}

function Timer({ workout }: { workout: Workout }) {
  const [now, setNow] = useState(Date.now)
  useEffect(() => {
    if (workout.paused_at || workout.finished_at) return
    const tick = () => setNow(Date.now())
    tick()
    const timer = window.setInterval(tick, 250)
    return () => window.clearInterval(timer)
  }, [workout.paused_at, workout.finished_at])
  const stop = workout.paused_at ?? workout.finished_at
  const elapsed = (stop ? Date.parse(stop) : now) - Date.parse(workout.started_at) - workout.paused_duration_ms
  return <p className="digits" aria-label="Tempo de treino">{clock(Math.max(0, Math.round(elapsed / 1000)))}</p>
}

function Strength({ workout, sets }: WorkoutDetails) {
  const action = useAction()
  const dialog = useRef<HTMLDialogElement>(null)
  const trigger = useRef<HTMLButtonElement>(null)
  const [exercise, setExercise] = useState('')
  const [dialogKey, setDialogKey] = useState(0)
  const path = '/workouts/' + workout.id
  const history = new Map<string, { name: string, sets: LiftingSet[] }>()
  workout.planned_exercises.forEach((name) => history.set(name.toLowerCase(), { name, sets: [] }))
  sets.forEach((set) => {
    const key = set.exercise.toLowerCase()
    const entry = history.get(key) ?? { name: set.exercise, sets: [] }
    entry.sets.push(set)
    history.set(key, entry)
  })
  const usesDialog = workout.planned_exercises.length > 0
  const active = !workout.finished_at

  function open(name: string, button: HTMLButtonElement) {
    trigger.current = button
    setExercise(name)
    setDialogKey((key) => key + 1)
    dialog.current?.showModal()
  }

  function setForm(name: string, inDialog: boolean) {
    const previous = history.get(name.toLowerCase())?.sets
    const prior = previous?.[previous.length - 1]
    return <form className="stack" onSubmit={(event) => {
      const form = event.currentTarget
      const data = formData(event)
      void action.run('POST', path + '/sets', { exercise: name || text(data, 'exercise'), reps: Number(data.get('reps')), weight: text(data, 'weight') }, 'Série registrada.', () => {
        if (inDialog) dialog.current?.close()
        else form.reset()
      })
    }}>
      {!name && <label>Exercício<input name="exercise" required maxLength={100} /></label>}
      <div className="fields"><label>Repetições<input name="reps" type="number" min="1" defaultValue={prior?.reps} required /></label>
        <label>Carga (kg)<input name="weight" inputMode="decimal" defaultValue={prior?.weight} required /></label></div>
      <div className="lifting-set-dialog-actions"><button className="primary" disabled={action.pending}>Salvar série</button>
        {inDialog && <button type="button" onClick={() => dialog.current?.close()}>Cancelar</button>}</div>
    </form>
  }

  return <div className="stack workout-strength">
    {action.feedback}
    {active && !usesDialog && <section className="glass panel"><h2>Registrar série</h2>{setForm('', false)}</section>}
    {Array.from(history, ([key, entry]) => <article className="glass panel" key={key}>
      <div className="card-title"><h2>{entry.name}</h2>{active && usesDialog && <button aria-haspopup="dialog" aria-label={'Adicionar série de ' + entry.name} onClick={(event) => open(entry.name, event.currentTarget)}><Icon name="plus" /> Série</button>}</div>
      {entry.sets.length ? <table><thead><tr><th>Série</th><th>Repetições</th><th>Carga (kg)</th></tr></thead>
        <tbody>{entry.sets.map((set, index) => <tr key={index}><td>{index + 1}</td><td>{set.reps}</td><td>{quantity(set.weight)}</td></tr>)}</tbody>
      </table> : <p className="muted">Nenhuma série registrada.</p>}
    </article>)}
    {active && <div className="workout-actions">
      {usesDialog && <button aria-haspopup="dialog" onClick={(event) => open('', event.currentTarget)}><Icon name="plus" /> Outro exercício</button>}
      <button className="primary" disabled={action.pending || sets.length === 0} onClick={() => void action.run('PATCH', path + '/finish', {}, 'Treino finalizado.')}>Finalizar treino</button>
    </div>}
    {active && usesDialog && <dialog className="glass panel lifting-set-dialog" ref={dialog} onClose={() => trigger.current?.focus()} aria-labelledby="set-title">
      <h2 id="set-title">{exercise || 'Registrar série'}</h2>{action.feedback}
      <div key={dialogKey}>{setForm(exercise, true)}</div>
    </dialog>}
  </div>
}

export function RoutinePage() {
  const query = useData<Routine[]>('/routines')
  const today = useData<{ day: string }>('/today')
  const current = today.data && new Date(today.data.day + 'T00:00:00Z').getUTCDay()
  return <><Heading title="Rotina semanal">
    <WorkoutNavigation routine />
    <p className="muted">A ficha do dia é aplicada ao iniciar a musculação.</p>
  </Heading>
    {!query.data ? <Loading error={query.error} /> : <ul className="weekly-routine glass" aria-label="Fichas da semana">
      {weekOrder.map((weekday) => {
        const template = query.data.find((routine) => routine.weekday === weekday)
        const label = template ? 'Editar ficha' : 'Cadastrar ficha'
        return <li className="weekly-day" key={weekday} aria-current={weekday === current ? 'date' : undefined}>
          <div className="weekly-day-title"><h2>{weekdays[weekday]}</h2>{weekday === current && <span className="eyebrow">Hoje</span>}</div>
          {template ? <ol className="weekly-day-exercises">{template.exercise_names.map((name) => <li key={name}>{name}</li>)}</ol>
            : <p className="muted weekly-day-exercises">Treino livre</p>}
          <Link to={`/rotina-semanal/${weekday}/edit`} className={'button weekly-day-action' + (template ? '' : ' quiet')} aria-label={label + ' de ' + weekdays[weekday]}>{label}</Link>
        </li>
      })}
    </ul>}
  </>
}

export function EditRoutinePage() {
  const segment = useParams().weekday ?? ''
  const weekday = Number(segment)
  const query = useData<Routine[]>('/routines')
  const navigate = useNavigate()
  const action = useAction()
  if (!/^[0-6]$/.test(segment)) return <NotFound />
  if (!query.data) return <Loading error={query.error} />
  const routine = query.data.find((entry) => entry.weekday === weekday)
  return <><Heading title={weekdays[weekday]}><WorkoutNavigation routine /></Heading>
    <section className="glass panel routine-editor"><h2>Ficha de musculação</h2>{action.feedback}
      <form className="stack" onSubmit={(event) => {
        const data = formData(event)
        void action.run('PUT', '/routines/' + weekday, { exercises: text(data, 'exercises') }, undefined, () => { void navigate('/rotina-semanal') })
      }}>
        <label>Exercícios<textarea name="exercises" rows={7} defaultValue={routine?.exercise_names.join('\n')} required aria-describedby="routine-help" /></label>
        <p className="muted" id="routine-help">Informe um exercício por linha.</p>
        <div className="workout-actions routine-editor-actions">
          <button className="primary" disabled={action.pending}>Salvar ficha</button>
          {routine && <button type="button" disabled={action.pending} onClick={() => {
            if (window.confirm('Remover ficha?')) void action.run('DELETE', '/routines/' + weekday, undefined, undefined, () => { void navigate('/rotina-semanal') })
          }}>Remover ficha</button>}
        </div>
      </form>
    </section></>
}
