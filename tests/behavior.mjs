import assert from 'node:assert/strict'
import test from 'node:test'

const base = process.env.FITTRACKER_TEST_URL ?? 'http://localhost:5150'

async function request(path, { method = 'GET', body, cookie, origin = base } = {}) {
  const response = await fetch(base + path, {
    method,
    headers: {
      Accept: 'application/json',
      Origin: origin,
      ...(cookie && { Cookie: cookie }),
      ...(body !== undefined && { 'Content-Type': 'application/json' }),
    },
    body: body === undefined ? undefined : JSON.stringify(body),
  })
  return response
}

async function login(email) {
  const response = await request('/api/session', {
    method: 'POST',
    body: { email, password: 'test-password-1234' },
  })
  assert.equal(response.status, 200)
  return response.headers.get('set-cookie').split(';')[0]
}

test('private routes, local entries, workouts, routines and logout', async () => {
  assert.equal((await request('/api/today')).status, 401)
  const cookie = await login('test@example.com')
  const other = await login('other@example.com')
  const read = async (path) => {
    const response = await request('/api' + path, { cookie })
    assert.equal(response.status, 200)
    assert.match(response.headers.get('cache-control'), /no-store/)
    return response.json()
  }
  const write = async (path, method, body, expected = 200) => {
    const response = await request('/api' + path, { cookie, method, body })
    assert.equal(response.status, expected, path)
    if (expected === 200) return response.json()
  }

  const existing = await request('/api/workouts/25', { cookie: other })
  assert.equal(existing.status, 200)
  const paused = await existing.json()
  assert.equal(paused.workout.started_at, '2026-11-24T12:45:00.123456Z')
  assert.equal(paused.workout.paused_duration_ms, 17000)
  assert.equal(paused.sets[0].weight, '27.125')
  assert.ok((await read('/progress')).water.some((point) => point.day === '2026-11-24' && point.milliliters === 300))
  assert.ok((await read('/labs')).some((lab) => lab.indicator === 'Glicemia' && lab.value === '89.5'))
  assert.deepEqual(await (await request('/api/labs', { cookie: other })).json(), [])
  const initial = await read('/today')
  await write('/water', 'POST', { milliliters: 250 })
  await write('/sleep', 'POST', { hours: 7, minutes: 30 })
  await write('/sleep', 'POST', { hours: 24, minutes: 1 }, 422)
  const today = await read('/today')
  assert.equal(today.water_ml, initial.water_ml + 250)
  assert.equal(today.sleep_minutes, 450)
  const weekday = new Date(today.day + 'T00:00:00Z').getUTCDay()
  await write('/routines/' + weekday, 'PUT', { exercises: 'Agachamento\nSupino' })

  const starts = await Promise.all(
    Array.from({ length: 3 }, () => write('/workouts', 'POST', { kind: 'strength' })),
  )
  assert.ok(starts.every((workout) => workout.id === starts[0].id))
  assert.deepEqual(starts[0].planned_exercises, ['Agachamento', 'Supino'])
  const workout = '/workouts/' + starts[0].id
  assert.equal((await request('/api' + workout, { cookie: other })).status, 404)
  await write('/routines/' + weekday, 'DELETE', undefined, 204)
  assert.deepEqual((await read(workout)).workout.planned_exercises, ['Agachamento', 'Supino'])
  assert.ok((await write(workout + '/pause', 'PATCH')).paused_at)
  await write(workout + '/finish', 'PATCH', {}, 422)
  await write(workout + '/sets', 'POST', { exercise: 'Supino', reps: 8, weight: '25.5' })
  assert.ok((await write(workout + '/finish', 'PATCH', {})).finished_at)
  const progress = await read('/progress')
  assert.ok(progress.exercises.some((entry) => entry.name === 'Supino'))

  const running = await write('/workouts', 'POST', { kind: 'running' })
  assert.notEqual(running.id, starts[0].id)
  assert.deepEqual(running.planned_exercises, [])
  const runPath = '/workouts/' + running.id
  await write(runPath + '/pause', 'PATCH')
  await new Promise((resolve) => setTimeout(resolve, 30))
  assert.ok((await write(runPath + '/resume', 'PATCH')).paused_duration_ms > 0)
  await write(runPath + '/finish', 'PATCH', { distance_km: '5', run_seconds: 60 }, 422)
  const result = await write(runPath + '/finish', 'PATCH', { distance_km: '5', run_minutes: 25 })
  assert.equal(result.pace_seconds, 300)
  await write(runPath, 'DELETE', undefined, 204)
  assert.ok((await read(runPath)).workout.finished_at)
  await write('/labs', 'POST', { indicator: ' Vitamina  D ', unit: 'ng/ml', value: '23,5', measured_on: today.day })
  assert.equal((await read('/labs'))[0].indicator, 'Vitamina D')

  await write('/profile', 'PATCH', { weight_kg: '70,5', birth_date: '1990-01-01' })
  assert.equal((await read('/profile')).weight_kg, '70.5')
  await write('/profile', 'PATCH', { weight_kg: '-2' }, 422)
  assert.equal((await read('/profile')).weight_kg, '70.5')

  assert.equal((await request('/api/session', {
    cookie, method: 'DELETE', origin: 'https://elsewhere.example',
  })).status, 403)
  await write('/session', 'DELETE', undefined, 204)
  assert.equal((await request('/api/today', { cookie })).status, 401)
})
