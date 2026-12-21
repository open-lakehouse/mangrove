# `@open-lakehouse/unity-catalog-client`

The **data-fetching half** of the Unity Catalog UI: the typed client, the
React-Query hooks, and the generated UC OpenAPI types. Split out from the
presentational `@open-lakehouse/unity-catalog-ui` package so the two concerns —
*talking to Unity Catalog* and *rendering it* — are not bundled together.

## Why it's separate

The presentational package should not hard-wire *how* UC data is fetched. This
package owns that, behind a seam, so the transport can be swapped without
touching a single component.

**UC coverage is fixed.** The hooks here encode the Unity Catalog
entity/resource/securable model (catalogs, schemas, tables, volumes, functions,
models, credentials, external locations) that the UI components are written
against — so the client's *API* is not the pluggable part. What's pluggable is
the transport **underneath** it (the same shape as headwaters' swappable
ConnectRPC `Transport`, one layer down at the `fetch`).

## The seam

The client follows the `@open-lakehouse/host` contract (trestle's
[`node/host`](https://github.com/open-lakehouse/trestle/tree/main/node/host)). A
host binds Unity Catalog under the module id `"unity-catalog"`
(`UNITY_CATALOG_MODULE_ID`), and every request resolves its transport on the
spot, in this order:

1. an explicit `fetch` passed to `createUnityCatalogFetchClient` /
   `createUnityCatalogClient`, or an explicit `client` passed to
   `<UnityCatalogProvider>`;
2. the override set by `setDefaultUnityCatalogFetch` (pass `null` to clear it);
3. the `unity-catalog` binding of the host: for `<UnityCatalogProvider>`, the
   nearest `<HostProvider>` (over the registered one); for the default client,
   the one passed to `registerHost`;
4. the platform `fetch`, so the UI still runs standalone on its own origin.

Because the lookup happens on every request, a host can register before or after
the client is built, and an environment switch reroutes the next request without
a new client.

```tsx
import { registerHost } from "@open-lakehouse/host";
import { UnityCatalogProvider } from "@open-lakehouse/unity-catalog-client/react";

registerHost(desktopHost); // binds "unity-catalog" to the desktop's proxy fetch
// …
<UnityCatalogProvider>{/* UC UI */}</UnityCatalogProvider>;
```

Hosts that don't implement the contract can still route UC calls through their
own fetch (auth, an IPC bridge, or an in-process wasm UC client that answers
`/api/2.1/unity-catalog/*` directly):

```ts
import { setDefaultUnityCatalogFetch } from "@open-lakehouse/unity-catalog-client";

setDefaultUnityCatalogFetch(myFetch);
```

or build a client with a fixed transport and inject it:

```tsx
<UnityCatalogProvider client={createUnityCatalogClient({ fetch: myFetch })}>
```

When the environment switches, key the UC subtree on
`useOptionalEnvironmentKey()` (or the host's `useEnvironmentKey()`) and clear the
query cache on the same key, so nothing cached for the old environment shows in
the new one.

A future **wasm UC client** is exactly this: a `fetch`-shaped adapter that
serves UC requests in-process. It requires **no change to the hooks or the
components** — that is the point of keeping the client separate and swapping only
the transport.

> Follow-up (not built yet): if a raw-`fetch` adapter proves awkward for the wasm
> client (mimicking `Request`/`Response`/URL parsing), a slightly higher-level UC
> transport interface could sit between the client and `fetch`. Deferred until
> the wasm client work starts.

## Public surface

Two entry points:

**`@open-lakehouse/unity-catalog-client`** (framework-free; any runtime with a
`fetch`, no React needed):

- **Client:** `createUnityCatalogFetchClient`, `fetchClient` (the default
  instance), `setDefaultUnityCatalogFetch`, `UNITY_CATALOG_MODULE_ID`,
  `UnityCatalogFetchClient`, `CreateUnityCatalogClientOptions`.
- **Helpers:** `parseUcError`, `objectFullName`.
- **Grants vocabulary:** `GrantSecurableType`, `GRANTABLE_PRIVILEGES` (the
  privileges each securable type takes, generated from the server's table into
  `src/grantable-privileges.json`), `normalizePrivilege` /
  `displayPrivilege` (the server answers `USE CATALOG`, accepts `USE_CATALOG`
  too), `OWNER_PRIVILEGE`.
- **Identity seam types:** `IdentityHost`, `PrincipalRef`, `PrincipalKind`,
  `PrincipalSearchOptions`, re-exported from `@open-lakehouse/host`: the
  principal directory a host provides as its `identity` capability.
- **SCIM identity host:** `createScimIdentityHost({ fetch?, baseUrl? })`, an
  `IdentityHost` over the server's read-only SCIM API
  (`/api/2.0/preview/scim/v2`): `search` asks `Users`, `Groups` and
  `ServicePrincipals`, `current` asks `Me` (`null` when signed out). It uses
  the client's default transport, so it follows the host's `unity-catalog`
  binding. The reference app mounts it with `<IdentityProvider>`.
- **UC OpenAPI types:** `CatalogInfo`, `SchemaInfo`, `TableInfo`, `Create*`,
  `List*`, `components`, `paths`, … (re-exported from `uc-types`).

```ts
import { createUnityCatalogFetchClient } from "@open-lakehouse/unity-catalog-client";

const uc = createUnityCatalogFetchClient({ baseUrl: "http://localhost:8080/api/2.1/unity-catalog" });
const { data, error } = await uc.GET("/catalogs");
```

**`@open-lakehouse/unity-catalog-client/react`** (React + TanStack Query; also
re-exports everything above):

- **Client:** `createUnityCatalogClient`, `defaultUnityCatalogClient`,
  `UnityCatalogClient`, `$api`.
- **Provider:** `UnityCatalogProvider`, `useUnityCatalog`.
- **Host helpers:** `useOptionalEnvironmentKey` (the host's environment key, or
  `null` without a host; unlike the host's own hook, it doesn't throw).
- **Identity:** `IdentityProvider`, `useIdentityHost` (the provider's
  directory, else the host's `identity`, else `undefined`).
- **Read hooks / query helpers:** `useCatalogs`, `useSchemas`, `useTables`,
  `useVolumes`, `useFunctions`, `useModels`, `useCredentials`,
  `useExternalLocations`, the `*Detail` hooks, `prefetch*`, `*DetailQuery`,
  `ucListKeys`, and `useGrants` / `grantsQuery` for a securable's grants.
- **Mutations / invalidators:** the `useCreate*` / `useUpdate*` / `useDelete*`
  hooks (including `useUpdateGrants`) and the `invalidate*` / `remove*` helpers.

`@open-lakehouse/host` is a **required** peer: the host app supplies the one
copy, so the client sees the host it registers. `react`, `react-dom` and
`@tanstack/react-query` are **optional** peers: only the `./react` entry needs
them.

## Codegen

- `bun run gen:api` — regenerate `src/uc-api.d.ts` from the canonical
  proto-derived spec `../../openapi/openapi.yaml` (produced by
  `just generate-openapi`) via `openapi-typescript`.

> These types are generated from mangrove's own canonical spec, so they stay in
> sync with the running server. Regeneration is wired into `just generate-openapi`
> and a CI drift guard fails the build if `uc-api.d.ts` is stale — never hand-edit
> it. The three inlined enums (`TableType`, `DataSourceFormat`, `VolumeType`) are
> derived from their carrying fields in `uc-types.ts` because gnostic inlines enum
> values rather than emitting named component schemas.

## Install

Published to **npmjs.com** (with npm provenance), and mirrored to GitHub
Packages. From npmjs no configuration is needed:

```bash
# framework-free client (browsers, Node ≥ 18, Bun, Deno), plus the host contract
bun add @open-lakehouse/unity-catalog-client @open-lakehouse/host
# React hosts using ./react also need its peers
bun add @open-lakehouse/unity-catalog-client @open-lakehouse/host @tanstack/react-query openapi-react-query react react-dom
```

To install from GitHub Packages instead, point the `@open-lakehouse` scope at
it in `.npmrc`:

```ini
@open-lakehouse:registry=https://npm.pkg.github.com
//npm.pkg.github.com/:_authToken=${NODE_AUTH_TOKEN}
```

GitHub Packages needs a token even to read. In GitHub Actions, the job's
`GITHUB_TOKEN` works (`permissions: packages: read`) once the consuming
repository has been granted read access in the package's settings. Elsewhere,
use a token with `read:packages`. Release tarballs carry a build-provenance
attestation (`gh attestation verify <file> -R open-lakehouse/mangrove`).

The package ships ESM (`dist/`, with declarations and source maps). Inside this
workspace, consumers resolve the `source` export condition straight to `src/`
instead (Vite `resolve.conditions` / TS `customConditions`), so no build step is
needed for local development. The `VITE_API_URL` default base URL only applies
when the host is built with Vite; pass `baseUrl` explicitly elsewhere.
