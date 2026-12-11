# Praytime core and API

This is the public `dwekat/praytime` repository, using Bun and Turbo.
The `@praytime/core` package is in `packages/praytime`.
Prayer calculation lives in `packages/praytime/src/PrayerTimes.ts`, methods in `packages/praytime/src/Method.ts`, and MoonSighting.com logic in `packages/praytime/src/moonsighting`.
Regression tests encode the Islamic Network PHP reference.

The Hono API in `apps/api/src/index.ts` exposes `/health` and `/v1/times` and serves its schema at `/openapi.json`.
Preserve per-field 400 responses and the UTC default when timezone is omitted.
The API consumes core through `workspace:*`, and Turbo builds core before the API.
The API Docker build uses the monorepo root as its context.

Run `bun install --frozen-lockfile`, `bun run lint`, `bun run build`, `bun run typecheck`, and `bun run test` from the repository root.
Run `bun run dev` and `bun run test:e2e` from `apps/api`. The latter exercises Docker.
Check API documentation and flag the companion site's developer documentation when API or package behavior changes.

Add a Changeset for every consumer-visible core change.
Use the existing bump and version scripts when versioning is part of an authorized release.
`.github/workflows/release.yml` governs releases. The `vX.Y.Z` tags drive npm trusted publishing through OIDC and image CI, with npm provenance.
Preserve the npm provenance repository URL and publish only when requested.
For the shared stack, see `../AGENTS.md` when the adjacent checkout exists.
