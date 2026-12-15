import assert from 'node:assert/strict'
import test from 'node:test'
import { createClient, PrayTimeError } from '@praytime/client'

const query = { latitude: 25.2048, longitude: 55.2708, date: '2026-12-11' }
const client = createClient({ apiKey: 'test-key' })
const result = {
  times: {
    Imsak: '05:26', Fajr: '05:36', Sunrise: '06:52', Dhuhr: '12:15', Asr: '15:15',
    Sunset: '17:30', Maghrib: '17:30', Isha: '19:00', Midnight: '00:11',
    Firstthird: '21:57', Lastthird: '02:24',
  },
  meta: {
    latitude: query.latitude, longitude: query.longitude, timezone: 'Asia/Dubai',
    method: { id: 8, name: 'Gulf', params: { Fajr: 19.5, Isha: '90 min' } },
    latitudeAdjustmentMethod: 'ANGLE_BASED', midnightMode: 'STANDARD', school: 'STANDARD',
    offset: { Fajr: 0 },
  },
}

test('sends only supported parameters and keeps the key in the header', async t => {
  const params = { ...query, timezone: 'Asia/Dubai', method: 'GULF', school: 'HANAFI',
    latitudeAdjustment: 'NONE', midnightMode: 'JAFARI', format: '24h', shafaq: 'general' }
  const mock = t.mock.method(globalThis, 'fetch', async () => Response.json(result))
  assert.deepEqual(await client.times({ ...params, apiKey: 'secret' }), result)
  const [url, options] = mock.mock.calls[0].arguments
  assert.equal(String(url), 'https://api.praytime.io/v1/times?' + new URLSearchParams(params))
  assert.equal(new Headers(options.headers).get('Authorization'), 'Bearer test-key')
  assert.equal(options.redirect, 'error')
  assert.ok(options.signal instanceof AbortSignal)
})

test('preserves numeric times and leaves defaults to the API', async t => {
  const times = Object.fromEntries(Object.keys(result.times).map(key => [key, 0]))
  const mock = t.mock.method(globalThis, 'fetch', async () => Response.json({ ...result, times }))
  assert.equal((await client.times({ ...query, format: 'Float' })).times.Fajr, 0)
  assert.equal(new URL(mock.mock.calls[0].arguments[0]).searchParams.has('timezone'), false)
})

test('reports validation errors and quota delays without retrying', async t => {
  const fields = { date: ['invalid'] }
  const mock = t.mock.method(globalThis, 'fetch', async () => Response.json({ error: fields }, { status: 400 }))
  await assert.rejects(client.times(query), { name: 'PrayTimeError', status: 400, fields })
  mock.mock.mockImplementation(async () => new Response('busy', { status: 429, headers: { 'Retry-After': '35' } }))
  await assert.rejects(client.times(query), { status: 429, retryAfterSeconds: 35 })
  assert.equal(mock.mock.callCount(), 2)
})

test('rejects broken or oversized successes', async t => {
  for (const body of ['bad', '{}', JSON.stringify({ ...result, times: {} }),
    JSON.stringify({ ...result, meta: {} }), JSON.stringify(result) + ' '.repeat(65536)]) {
    t.mock.method(globalThis, 'fetch', async () => new Response(body))
    await assert.rejects(client.times(query), PrayTimeError)
  }
})

test('rejects invalid keys and omits sensitive transport errors', async t => {
  for (const apiKey of ['', ' ', 'a\nb']) assert.throws(() => createClient({ apiKey }), TypeError)
  t.mock.method(globalThis, 'fetch', async () => { throw new Error('test-key') })
  await assert.rejects(client.times(query), error => error instanceof PrayTimeError && !String(error).includes('test-key'))
})

test('uses a ten second deadline and reports a typed timeout', async t => {
  const signal = AbortSignal.abort()
  const timeout = t.mock.method(AbortSignal, 'timeout', () => signal)
  t.mock.method(globalThis, 'fetch', async (_, options) => options.signal.throwIfAborted())
  await assert.rejects(client.times(query), { name: 'PrayTimeError', message: 'PrayTime request timed out' })
  assert.deepEqual(timeout.mock.calls[0].arguments, [10000])
})

test('cancels a streaming body when it exceeds the byte limit', async t => {
  let cancelled = false
  const stream = new ReadableStream({
    start(controller) {
      controller.enqueue(new Uint8Array(65536))
      controller.enqueue(new Uint8Array(1))
    },
    cancel() { cancelled = true },
  })
  t.mock.method(globalThis, 'fetch', async () => new Response(stream))
  await assert.rejects(client.times(query), PrayTimeError)
  assert.ok(cancelled)
})
