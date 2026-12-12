import { PrayerTimes } from "../../praytime/src/PrayerTimes";
import { getMethodCodes } from "../../praytime/src/Method";
import type { CalculationMethod, LatitudeAdjustment, MidnightMode, School, TimeFormat } from "../../praytime/src/types";
import type { Shafaq } from "../../praytime/src/moonsighting";

type Input = {
  date: string;
  latitude: number;
  longitude: number;
  timezone?: string;
  method?: CalculationMethod;
  school?: School;
  latitudeAdjustment?: LatitudeAdjustment;
  midnightMode?: MidnightMode;
  format?: TimeFormat;
  shafaq?: Shafaq;
  elevation?: number;
  offsets?: Record<string, number>;
};

const dubai = {
  date: "2026-12-13", latitude: 25.2048, longitude: 55.2708, timezone: "Asia/Dubai",
};
const london = {
  date: "2014-04-24", latitude: 51.508515, longitude: -0.1254872, timezone: "Europe/London",
};
const testCases: [string, Input][] = getMethodCodes().map((method) => [
  `method ${method}`, { ...dubai, method },
]);
testCases.push(
  ["default UTC", { ...dubai, timezone: undefined }],
  ["London, known upstream reference", { ...london, method: "ISNA" }],
  ["London, winter offset", { ...london, date: "2026-12-13", format: "iso8601" }],
  ["New York, standard offset", { ...dubai, date: "2026-03-06", latitude: 40.7128, longitude: -74.006, timezone: "America/New_York" }],
  ["New York, daylight offset", { ...dubai, date: "2026-03-09", latitude: 40.7128, longitude: -74.006, timezone: "America/New_York" }],
  ["High latitude, following day", { ...london, latitude: 70, longitude: -10, method: "ISNA", format: "iso8601" }],
  ["High latitude, preceding day", { ...london, latitude: 70, longitude: 40, method: "ISNA", format: "iso8601" }],
  ["High latitude, mid-night division", { ...london, latitude: 67.104732, longitude: 67.104732, latitudeAdjustment: "MIDDLE_OF_THE_NIGHT" }],
  ["High latitude, one seventh", { ...london, latitude: 67.104732, longitude: 67.104732, latitudeAdjustment: "ONE_SEVENTH" }],
  ["High latitude, no adjustment", { ...london, latitude: 67.104732, longitude: 67.104732, latitudeAdjustment: "NONE" }],
  ["Pole, clamped astronomical result", { ...london, latitude: 90, date: "2026-06-21" }],
  ["Kathmandu quarter-hour offset", { ...dubai, latitude: 27.7172, longitude: 85.324, timezone: "Asia/Kathmandu", format: "iso8601" }],
  ["Newfoundland half-hour offset", { ...dubai, latitude: 47.5615, longitude: -52.7126, timezone: "America/St_Johns", format: "iso8601" }],
  ["Auckland numeric hours", { ...dubai, latitude: -36.8509, longitude: 174.7645, timezone: "Pacific/Auckland", format: "Float" }],
  ["Jakarta Hanafi, 12h", { ...dubai, latitude: -6.2088, longitude: 106.8456, timezone: "Asia/Jakarta", school: "HANAFI", format: "12h" }],
  ["Jakarta 12hNS", { ...dubai, latitude: -6.2088, longitude: 106.8456, timezone: "Asia/Jakarta", format: "12hNS" }],
  ["Jafari override", { ...dubai, method: "ISNA", midnightMode: "JAFARI" }],
  ["Elevation and tuning", { ...dubai, latitude: 27.7172, longitude: 85.324, timezone: "Asia/Kathmandu", elevation: 1380, offsets: { Dhuhr: 4, Isha: -2 } }],
  ["MoonSighting southern general", { ...dubai, latitude: -33.865, longitude: 151.2094, timezone: "Australia/Sydney", method: "MOONSIGHTING" }],
  ["MoonSighting southern ahmer", { ...dubai, latitude: -33.865, longitude: 151.2094, timezone: "Australia/Sydney", method: "MOONSIGHTING", shafaq: "ahmer" }],
  ["MoonSighting northern abyad", { ...london, method: "MOONSIGHTING", shafaq: "abyad" }],
);

for (const [name, input] of testCases) {
  const pt = new PrayerTimes(input.method, input.school);
  if (input.shafaq) pt.setShafaq(input.shafaq);
  if (input.offsets) pt.tune(input.offsets);
  const times = pt.getTimes(
    new Date(`${input.date}T00:00:00Z`), input.latitude, input.longitude, input.elevation,
    input.latitudeAdjustment, input.midnightMode, input.format, input.timezone ?? "UTC",
  );
  console.log(JSON.stringify({ name, input, times, meta: pt.getMeta() }));
}
