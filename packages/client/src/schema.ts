type Coordinates = { latitude: number; longitude: number }

export interface TimesQuery extends Coordinates {
  date: string
  timezone?: string
  method?: 'MWL' | 'ISNA' | 'EGYPT' | 'MAKKAH' | 'KARACHI' | 'TEHRAN' | 'JAFARI'
    | 'GULF' | 'KUWAIT' | 'QATAR' | 'SINGAPORE' | 'FRANCE' | 'TURKEY' | 'RUSSIA'
    | 'MOONSIGHTING' | 'DUBAI' | 'JAKIM' | 'TUNISIA' | 'ALGERIA' | 'KEMENAG'
    | 'MOROCCO' | 'PORTUGAL' | 'JORDAN' | 'CUSTOM'
  school?: 'STANDARD' | 'HANAFI'
  latitudeAdjustment?: 'MIDDLE_OF_THE_NIGHT' | 'ANGLE_BASED' | 'ONE_SEVENTH' | 'NONE'
  midnightMode?: 'STANDARD' | 'JAFARI'
  format?: '24h' | '12h' | '12hNS' | 'Float' | 'iso8601'
  shafaq?: 'general' | 'ahmer' | 'abyad'
}

const names = [
  'Imsak', 'Fajr', 'Sunrise', 'Dhuhr', 'Asr', 'Sunset', 'Maghrib', 'Isha',
  'Midnight', 'Firstthird', 'Lastthird',
] as const

export interface TimesResponse {
  times: Record<typeof names[number], string | number>
  meta: Coordinates & {
    timezone: string
    method: {
      id: number
      name: string
      params: Record<string, string | number>
      location?: Coordinates
    }
    latitudeAdjustmentMethod: string
    midnightMode: string
    school: string
    offset: Record<string, number>
  }
}

export function isObject(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value)
}

function isValue(value: unknown): boolean {
  return typeof value === 'string' || Number.isFinite(value)
}

function hasCoordinates(value: unknown): value is Record<string, unknown> & Coordinates {
  return isObject(value) && Number.isFinite(value.latitude) && Number.isFinite(value.longitude)
}

function isMethod(value: unknown): boolean {
  return isObject(value) && Number.isInteger(value.id) && typeof value.name === 'string'
    && isObject(value.params) && Object.values(value.params).every(isValue)
    && (value.location === undefined || hasCoordinates(value.location))
}

export function isTimesResponse(value: unknown): value is TimesResponse {
  if (!isObject(value)) return false
  const { times, meta } = value
  if (!isObject(times) || !names.every(name => isValue(times[name]))) return false
  return hasCoordinates(meta) && isMethod(meta.method)
    && ['timezone', 'latitudeAdjustmentMethod', 'midnightMode', 'school'].every(key => typeof meta[key] === 'string')
    && isObject(meta.offset) && Object.values(meta.offset).every(Number.isFinite)
}
