# Angular shop

Public CSR shop for LocoRealt listings (not a Cargo workspace member).

## Run

```bash
# API (repo root)
make db-up db-seed
make run-api

# Shop (this directory)
npm ci
npm start
# http://127.0.0.1:4244
```

Dev proxy: browser `/api/*` → API root (`LOCOREALT_BIND`, default `127.0.0.1:8081`).
Override with `LOCOREALT_API_PROXY=http://127.0.0.1:8090`.

## Quality gates

```bash
npm run format:check
npm run lint
npm test -- --watch=false
npm run build
```

Or from the repo root: `make angular-ci`.

## What it covers

- Catalog list with category/geo/deal filters
- Listing detail
- Register / login / logout (bearer in `localStorage`)
- My listings CRUD (authenticated)

Admin lives under [`../../admin/angular`](../../admin/angular).
