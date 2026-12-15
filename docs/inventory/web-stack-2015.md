# Inventory: 2015–2016 Web Stack

**Sources:** `reference/bt-web-api`, `reference/bt-cli`, `reference/bt-vm`, `reference/bt-web-frontend`,
`reference/archive/{bt-api, bt-cli, brewtheory-frontend, bt-frontend.old}`
**Era:** scaffolded Aug–Sep 2015, picked up again Jun–Jul 2016, last touched 2016-12-22.

## Lineage

| Older (archive) | Superseded by | Notes |
|---|---|---|
| `archive/bt-api` (2015, goji, about 30 LOC) | `bt-web-api` | Same first 6 commits; the 2016 refactor moved to gorilla/mux + logrus |
| `archive/bt-cli` (2015) | `bt-cli` | Same 4 base commits |
| `archive/bt-frontend.old` (empty README) | `archive/brewtheory-frontend` | Root commit shared; the real work happened Jul–Dec 2016 |
| `bt-vm` | none (abandoned) | Its README says plain VirtualBox replaced Vagrant |
| `bt-web-frontend` | none | **An empty directory**, never filled |

## bt-web-api: Go REST API

**State:** a good service skeleton with **no persistence** (`User.Save()` hashes and discards) and 2 endpoints.

- **Stack:** GOPATH + `gvt` vendoring; gorilla/mux, urfave/cli, logrus, braintree/manners, jwt-go,
  x/crypto/scrypt, lib/pq (vendored, unused).
- **Routes:** `POST /api/auth/{user}` returns a JWT. `POST /api/user/{user}` creates a user and needs an existing user's token.
- **Auth:** scrypt (N=2^14, r=8, p=1) + an HMAC-SHA256 server-side pepper + constant-time compare.
  RSA-signed JWTs with no expiry.
- **Ops patterns:** a JSON config with CLI flag and env var overrides (`BREWTHEORY_API_*`); **SIGHUP hot-reload**
  of config and log files; graceful shutdown; JSON structured logs with request IDs; a JSON error envelope;
  configurable URL root. Packaged as a `.deb` via fpm into `/opt/brewtheory/versions/...`, with an upstart service.
- **Bugs (don't port them):** the route prefix is doubled (`/api/api/...`); the signing method is `"RSA256"`, which
  doesn't exist; a claim name is misspelled and would panic; auth failures return 404; CORS reflects any origin with
  credentials; **a real-looking `hmac_key` is committed** in `conf/api.json`.

## bt-cli: Go admin CLI

A stub that doesn't compile. It has one `user` command with no subcommands. The config and log code is copied from
the API. The intent was a DB-direct admin tool that shares the password pepper.

## bt-vm: Vagrant + Chef dev VM (abandoned)

Ubuntu Bionic, chef_solo provisioning **MySQL 5.6, memcached, nginx**, and a self-signed `*.brewtheory.local` cert.
**A MySQL root password is committed** in the cookbook attributes. Note the indecision: the 2015 code targeted
MySQL and the 2016 code switched to Postgres, but neither had a schema here (see [bt-schema](bt-schema.md)).

## archive/brewtheory-frontend: React SPA (2016)

**State:** a shell. The nav, footer, routing, and one lazy placeholder page work in principle. Login and signup are empty.

- **Stack:** React 15, react-router 2, MobX 2, axios, Webpack 2 beta, Babel 6, Sass + Bourbon/Neat,
  ESLint airbnb.
- **Components:** MobX observer form inputs, an `asForm` HOC, a CSS-only modal, Refills nav and footer markup.
- **Look:** PT Sans (body) + Titillium Web (headings), action color `#477DCA`.

### Information architecture (from the nav)

```
Community · Database · Tools
  Tools → Conversions · Brew Day · Packaging (Carbonation, Priming) · Fermentation (Attenuation, Pitch Rate)
Signup · Login · Search
Footer: About · Contact · Products · Terms · Privacy · social links
```

### Planned features (TODO.md): the most valuable artifact in this slice

- **Site shell:** logo, homepage, login/signup modals, authenticated routes, user dashboard
- **Reference database:** styles, ingredients, companies (a landing page and an entry page for each)
- **Tools / calculators:** water profile; pitch rate; attenuation; brew-day timer; carbonation; priming;
  bottle estimator; yeast starter; unit conversion; hydrometer temperature correction; refractometer conversion;
  boil-off; gravity adjustment; dilution
- **Recipes & user:** recipe builder, recipe view, user recipe list, inventory, equipment profiles, user profile

## Implemented vs. planned

The **only implemented domain work in this slice is user auth**, and it has bugs. There is no brewing code at all.
Everything brewing-related exists only as planned features.

## Worth carrying forward

- The **feature backlog and IA**: Database / Tools grouped by brewing phase / Recipes / Inventory /
  Equipment / Community.
- **Password storage pattern** (memory-hard KDF + pepper + constant-time compare). Today that would be argon2id.
- **Ops patterns:** config precedence (flags > env > file), hot reload, structured logs with request IDs,
  graceful shutdown, a consistent error envelope.
- An **admin CLI that shares libraries and config** with the server.

## Not worth keeping

All tooling (GOPATH/gvt, Rake, Webpack 2, Babel 6, Bourbon, MobX 2, legacy context), upstart/fpm/Vagrant/Chef,
self-managed MySQL/memcached/nginx, and the security anti-patterns listed above.

## Assets

No real branding. The images in `archive/brewtheory-frontend/images/` are Refills placeholders and stock social
icons. Identity details: vendor "The Quantum Fish" (tQF), dev domain `brewtheory.local`.
