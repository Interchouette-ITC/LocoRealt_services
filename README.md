# LocoRealt_services

Real-estate agency site: **listings catalog**, **account area**, and **staff tools**.

Same product idea as [Pavelito113/LocoRealt_services](https://github.com/Pavelito113/LocoRealt_services) (ASP.NET), rebuilt here as:

| Piece | What it is                                      |
| ----- | ----------------------------------------------- |
| API   | Rust HTTP server (Postgres)                     |
| Shop  | Angular site to browse and manage listings      |
| Admin | Angular back-office for staff                   |

## Local UI

| App   | Path             | Dev URL                   |
| ----- | ---------------- | ------------------------- |
| Shop  | `shops/angular`  | http://127.0.0.1:4244     |
| Admin | `admin/angular`  | http://127.0.0.1:4245     |

```bash
make run-api          # API on :8081
make shop-angular     # public catalog
make admin-angular    # staff back-office
make angular-ci       # format + lint + test + build both apps
```

Dev proxy: browser `/api` → `http://127.0.0.1:8081`.

## Status

API + Angular shop/admin are in tree. Use `make lint`, `make test`, and `make angular-ci` before shipping UI changes.
