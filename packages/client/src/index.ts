import { isObject, isTimesResponse, type TimesQuery, type TimesResponse } from './schema.js'

export type { TimesQuery, TimesResponse }

type Fields = Record<string, string[]>

export class PrayTimeError extends Error {
  override name = 'PrayTimeError'

  constructor(
    message: string,
    readonly status?: number,
    readonly fields?: Fields,
    readonly retryAfterSeconds?: number,
  ) {
    super(message)
  }
}

function buildURL(query: TimesQuery): URL {
  const url = new URL('https://api.praytime.io/v1/times')
  const keys = [
    'latitude', 'longitude', 'date', 'timezone', 'method', 'school',
    'latitudeAdjustment', 'midnightMode', 'format', 'shafaq',
  ] as const
  for (const key of keys) {
    const value = query[key]
    if (value === undefined) continue
    if (typeof value === 'string' && value.length > 2048) throw new TypeError('Query too long')
    url.searchParams.set(key, String(value))
  }
  if (url.search.length > 2049) throw new TypeError('Query too long')
  return url
}

async function readBody(response: Response): Promise<unknown> {
  if (!response.body) return undefined
  const reader = response.body.getReader()
  const bytes = new Uint8Array(65536)
  let length = 0
  for (let i = 0; i <= bytes.length; i++) {
    const { done, value } = await reader.read()
    if (done) return JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes.subarray(0, length)))
    if (length + value.byteLength > bytes.length) break
    bytes.set(value, length)
    length += value.byteLength
  }
  await reader.cancel()
  return undefined
}

function isFields(value: unknown): value is Fields {
  return isObject(value) && Object.values(value).every(
    messages => Array.isArray(messages) && messages.every(message => typeof message === 'string'),
  )
}

async function parse(response: Response): Promise<TimesResponse> {
  const body = await readBody(response).catch(() => undefined)
  const { status } = response
  if (status === 200) {
    if (isTimesResponse(body)) return body
    throw new PrayTimeError('Invalid PrayTime response', status)
  }
  const fields = isObject(body) && isFields(body.error) ? body.error : undefined
  const retry = Number(response.headers.get('Retry-After'))
  const delay = Number.isSafeInteger(retry) && retry > 0 ? retry : undefined
  throw new PrayTimeError(`PrayTime request failed (HTTP ${status})`, status, fields, delay)
}

export function createClient({ apiKey }: { apiKey: string }) {
  if (typeof apiKey !== 'string' || !/^[!-~]+$/.test(apiKey)) {
    throw new TypeError('A valid PrayTime API key is required')
  }
  return {
    async times(query: TimesQuery): Promise<TimesResponse> {
      const url = buildURL(query)
      const signal = AbortSignal.timeout(10000)
      try {
        const response = await fetch(url, {
          headers: { Authorization: `Bearer ${apiKey}` },
          redirect: 'error',
          signal,
        })
        return await parse(response)
      } catch (error) {
        if (signal.aborted) throw new PrayTimeError('PrayTime request timed out')
        if (error instanceof PrayTimeError) throw error
        throw new PrayTimeError('PrayTime request failed')
      }
    },
  }
}
