# Angular admin

Staff back-office for LocoRealt (not a Cargo workspace member).

## Run

```bash
# API (repo root)
make db-up db-seed
make run-api

# Admin (this directory)
npm ci
npm start
# http://127.0.0.1:4245
```

Dev proxy: browser `/api/*` → API root (`LOCOREALT_BIND`, default `127.0.0.1:8081`).

## Quality gates

```bash
npm run format:check
npm run lint
npm test -- --watch=false
npm run build
```

Or from the repo root: `make angular-ci`.

## What it covers

- Login for Admin / Agent
- Categories, sub-categories, listing types and statuses
- Geo countries / regions / cities
- Users and role assignment
- Listing moderation (visibility and status)
