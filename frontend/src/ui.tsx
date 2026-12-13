import { useEffect, useState, type FormEvent, type ReactNode } from 'react'
import { useQuery, useQueryClient } from '@tanstack/react-query'
import { Link, Navigate, Outlet, useLocation, useNavigate } from 'react-router'
import { ApiError, request } from './api/client'

const icons = {
  pulse: 'M2 13h5l3-9 4 16 3-9h5',
  today: 'M3 10l9-7 9 7v10h-6v-6H9v6H3z',
  workouts: 'M3 9v6m3-9v12m12-12v12m3-9v6M6 12h12',
  dashboard: 'M3 4v16h18M6 15l5-6 4 3 6-8',
  labs: 'M9 3h6m-5 0v6L4 19q-1 2 2 2h12q3 0 2-2L14 9V3M7 15h10',
  profile: 'M16 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0ZM4 21v-1a6 6 0 0 1 6-6h4a6 6 0 0 1 6 6v1',
  water: 'M12 2C10 6 5 11 5 15a7 7 0 0 0 14 0c0-4-5-9-7-13z',
  sleep: 'M20 15a8 8 0 0 1-11-11 9 9 0 1 0 11 11z',
  clock: 'M12 4a8 8 0 1 0 .1 0M12 8v5l3 2',
  calendar: 'M8 3v4m8-4v4M4 10h16M5 5h14a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z',
  plus: 'M12 5v14M5 12h14',
  exit: 'M10 4H4v16h6m4-13 5 5-5 5m-5-5h10',
}

export function Icon({ name }: { name: keyof typeof icons }) {
  return <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true" className="icon"><path d={icons[name]} /></svg>
}

export function useData<T>(path: string) {
  return useQuery({ queryKey: [path], queryFn: () => request<T>('GET', path), retry: false })
}

export function useAction() {
  const client = useQueryClient()
  const [pending, setPending] = useState(false)
  const [message, setMessage] = useState<{ type: 'alert' | 'notice', text: string }>()
  async function run<T>(method: string, path: string, body?: unknown, success?: string, done?: (value: T) => void) {
    setPending(true)
    setMessage(undefined)
    try {
      const value = await request<T>(method, path, body)
      await client.invalidateQueries({ predicate: (query) => query.queryKey[0] !== '/session' })
      if (success) setMessage({ type: 'notice', text: success })
      done?.(value)
    } catch (error) {
      setMessage({ type: 'alert', text: error instanceof Error ? error.message : 'Tente novamente.' })
    } finally {
      setPending(false)
    }
  }
  return { pending, run, feedback: message && <p className={'flash ' + message.type} role={message.type === 'alert' ? 'alert' : 'status'}>{message.text}</p> }
}

export function formData(event: FormEvent<HTMLFormElement>) {
  event.preventDefault()
  return new FormData(event.currentTarget)
}

export function text(data: FormData, key: string) {
  return String(data.get(key) ?? '')
}

export function Heading({ title, subtitle, children }: { title: string, subtitle?: string, children?: ReactNode }) {
  useEffect(() => { document.title = title + ' · FitTracker' }, [title])
  return <header className="page-heading">{subtitle && <p className="eyebrow"><i /> {subtitle}</p>}<h1>{title}<span>.</span></h1>{children}</header>
}

export function Loading({ error }: { error?: Error | null }) {
  return <p className={error ? 'flash alert' : 'muted'} role={error ? 'alert' : 'status'}>{error?.message ?? 'Carregando…'}</p>
}

export function NotFound() {
  return <><Heading title="Página não encontrada" /><Link to="/" className="primary">Voltar para Hoje</Link></>
}

function Brand() {
  return <Link to="/" className="brand" aria-label="FitTracker"><span className="brand-mark"><Icon name="pulse" /></span><span>Fit<span className="light">Tracker</span></span></Link>
}

const nav = [
  ['/', 'today', 'Hoje'], ['/workouts', 'workouts', 'Treinos'], ['/evolucao', 'dashboard', 'Evolução'],
  ['/exames', 'labs', 'Exames'], ['/perfil', 'profile', 'Perfil'],
] as const

export function Layout() {
  const session = useData<{ email: string }>('/session')
  const client = useQueryClient()
  const action = useAction()
  const location = useLocation()
  if (session.error instanceof ApiError && session.error.status === 401) {
    return <Navigate to="/session/new" state={{ returnTo: location.pathname + location.search }} replace />
  }
  if (!session.data) return <main><Loading error={session.error} /></main>
  return <>
    <header className="mast"><div className="bar"><Brand />
      <nav aria-label="Navegação principal">{nav.map(([path, icon, label]) => {
        const selected = location.pathname === path || (path === '/workouts' && /^\/(workouts\/|rotina-semanal)/.test(location.pathname))
        return <Link to={path} key={path} aria-current={selected ? 'page' : undefined}><Icon name={icon} /><span>{label}</span></Link>
      })}</nav>
      <button className="quiet exit" disabled={action.pending} onClick={() => void action.run('DELETE', '/session', undefined, undefined, () => client.clear())}><Icon name="exit" /> Sair</button>
    </div></header>
    <main>{action.feedback}<Outlet /></main>
  </>
}

export function Login() {
  const action = useAction()
  const session = useData<{ email: string }>('/session')
  const client = useQueryClient()
  const navigate = useNavigate()
  const location = useLocation()
  const target = location.state?.returnTo ?? '/'
  if (session.data) return <Navigate to={target} replace />
  return <><header className="mast"><div className="bar"><Brand /></div></header><main>
    <div className="login-shell">
      <div className="cover"><img src="/pista.jpg" alt="" fetchPriority="high" />
        <div className="cover-copy"><span className="line" /><h2>Diário de<br /><em>treino.</em></h2></div>
      </div>
      <section className="login-panel">
      <p className="eyebrow"><i /> Acesso pessoal</p>
      <Heading title="Entrar" />
      <p className="muted">Acesse seus treinos e registros diários.</p>
      {action.feedback}
      <form className="stack" onSubmit={(event) => {
        const data = formData(event)
        void action.run<{ email: string }>('POST', '/session', { email: text(data, 'email'), password: text(data, 'password') }, undefined, (user) => {
          client.setQueryData(['/session'], user)
          void navigate(target, { replace: true })
        })
      }}>
        <label>E-mail<input name="email" type="email" autoComplete="username" required /></label>
        <label>Senha<input name="password" type="password" autoComplete="current-password" required /></label>
        <button className="primary" disabled={action.pending}>Entrar no FitTracker</button>
      </form>
    </section></div>
  </main></>
}

export const quantity = (value: string | number) => Number(value).toLocaleString('pt-BR', { maximumFractionDigits: 12 })
export const dateLabel = (day: string) => new Intl.DateTimeFormat('pt-BR', { timeZone: 'UTC' }).format(new Date(day + 'T00:00:00Z'))
export const dateTime = (iso: string) => new Intl.DateTimeFormat('pt-BR', { timeZone: 'America/Sao_Paulo', dateStyle: 'short', timeStyle: 'short' }).format(new Date(iso))

export function clock(seconds: number) {
  const hours = Math.floor(seconds / 3600)
  const minutes = Math.floor(seconds / 60) % 60
  const remainder = String(seconds % 60).padStart(2, '0')
  return hours ? hours + ':' + String(minutes).padStart(2, '0') + ':' + remainder : minutes + ':' + remainder
}
