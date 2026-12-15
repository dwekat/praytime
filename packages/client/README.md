# Hosted API client for JavaScript and TypeScript

This SDK calls the hosted Praytime API. For offline calculations, see [@praytime/core](https://github.com/dwekat/praytime/tree/main/packages/praytime).

Install version 0.1.0

```sh
npm install @praytime/client@0.1.0
```

Use your API key only on a trusted server. Set `PRAYTIME_API_KEY` in the server environment and keep it out of source control and browser code.

```ts
import { createClient } from '@praytime/client';

const apiKey = process.env.PRAYTIME_API_KEY;
if (!apiKey) throw new Error('PRAYTIME_API_KEY is required');

const client = createClient({ apiKey });
const { times } = await client.times({
  latitude: 25.2048,
  longitude: 55.2708,
  date: '2026-12-11',
  timezone: 'Asia/Dubai',
  method: 'GULF',
});
console.log(times.Fajr);
```
