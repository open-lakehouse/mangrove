# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.25](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.24...olai-uc-server-v0.0.25) - 2026-12-21

### Added

- *(handlers)* [**breaking**] add CatalogDoesNotExist and SchemaDoesNotExist errors (#396)

### Fixed

- reject privileges that don't apply to the securable (#401)
- return InvalidArgument's reason to clients (#400)
- check the schema before the external location on a Delta v1 EXTERNAL create (#398)
- answer NoSuchSchemaException for a Delta v1 table in a missing schema (#397)
- refuse a Delta v1 table whose schema does not exist (#395)
- refuse a table whose schema does not exist (#394)
- refuse a schema whose catalog does not exist (#390)

## [0.0.24](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.23...olai-uc-server-v0.0.24) - 2026-11-24

### Added

- wrap data keys through a key service (#384)

### Changed

- use olai-auth 0.0.6's PgNeonUserStatus (#383)

### Fixed

- accept every securable name Unity Catalog accepts (#379)

## [0.0.23](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.22...olai-uc-server-v0.0.23) - 2026-11-16

### Fixed

- send open_grant_form's A2UI resource only to MCP Apps clients (#373)

## [0.0.22](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.21...olai-uc-server-v0.0.22) - 2026-11-16

### Fixed

- answer OK on uc mcp serve's /health (#368)

## [0.0.21](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.20...olai-uc-server-v0.0.21) - 2026-11-16

### Added

- *(uc-a2ui)* A2UI grant form and the MCP App that hosts it (#360)

### Build

- *(docker)* ship uc in the mangrove image (#366)

### Changed

- extract a controlled GrantForm (#359)

## [0.0.20](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.19...olai-uc-server-v0.0.20) - 2026-11-15

### Added

- read-only SCIM directory with pluggable user sources (#355)
- an IdentityHost over the SCIM API (#356)

## [0.0.19](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.18...olai-uc-server-v0.0.19) - 2026-11-15

### Added

- [**breaking**] trusted compute waives EXTERNAL USE on vends (#350)
- manage grants from a Permissions tab (#351)

## [0.0.18](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.17...olai-uc-server-v0.0.18) - 2026-11-15

### Added

- [**breaking**] authorize API operations against Cedar grants (#344)
- grants API and the generated authorization vocabulary (#343)

## [0.0.17](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.16...olai-uc-server-v0.0.17) - 2026-11-14

### Added

- trusted-vending startup interlock and vend audit log (#340)
- trusted Neon vending via vending.neon config (#339)

## [0.0.16](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.15...olai-uc-server-v0.0.16) - 2026-11-14

### Added

- Cedar policy over olai-auth's Authorizer and EXTERNAL USE (#336)
- olai-auth authentication mode (#335)
- [**breaking**] atomic apply_update, commit retries, authz order (#321)

### Changed

- move olai-uc-datafusion and the wasm engine to hydrofoil (#317)

### Fixed

- honour the Delta port authz contract and vend through trestle's Vendor (#325)

## [0.0.15](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.14...olai-uc-server-v0.0.15) - 2026-11-13

### Changed

- spec-driven resource forms (#315)

### Fixed

- report a missing table as NoSuchTableException on /delta/v1 (#312)
- scope optimistic deletes and purge stale caches (#308)
- unblock schema create and storage edits (#309)

## [0.0.14](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.13...olai-uc-server-v0.0.14) - 2026-11-10

### Added

- read-only file and diff viewers (#303)

### Build

- build on @open-lakehouse/host 0.0.2 (#304)

## [0.0.13](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.12...olai-uc-server-v0.0.13) - 2026-11-09

### Added

- *(node)* publish the Unity Catalog UI packages (#298)
- default the environment scope to the host (#297)
- fall back to the @open-lakehouse/host binding (#296)
- *(node)* publish-ready builds and DESIGN.md contracts for the UI packages (#209) (#216)
- *(node)* [**breaking**] publish the UC Node and TS clients to GitHub Packages (#208) (#214)
- reusable Monaco editor package for the volumes integration (#149)

### Changed

- *(node)* replace node/ui-kit with trestle's @open-lakehouse/ui-kit (#295)

## [0.0.12](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.11...olai-uc-server-v0.0.12) - 2026-11-02

### Added

- embed the server without a socket (#293)
- refuse deleting an external location in use (#285)
- search resources and index storage locations (#283)

### Changed

- [**breaking**] build the upstream proxy on the client handler impls (#291)

### Performance

- index stored location keys (#290)
- look up overlapping and staging locations by key (#284)

## [0.0.10](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.9...olai-uc-server-v0.0.10) - 2026-10-31

### Added

- restore the shares, recipients and providers models (#264)
- [**breaking**] per-resource features and clients as handlers (#261) (#268)

### Changed

- [**breaking**] extract handler traits into olai-uc-handlers (#262) (#265)

### Documentation

- consolidate and correct agent instructions (#274)

### Performance

- [**breaking**] standalone storage-access store with indexed location resolution (#254) (#273)

## [0.0.9](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.8...olai-uc-server-v0.0.9) - 2026-10-30

### Added

- [**breaking**] align Unity Catalog protos with the Databricks API reference (#251)
- *(node)* publish-ready builds and DESIGN.md contracts for the UI packages (#209) (#216)
- *(node)* [**breaking**] publish the UC Node and TS clients to GitHub Packages (#208) (#214)
- *(release)* commit-driven Changesets pipeline for JS packages (dormant) (#183)
- *(query-wasm)* volume-files write path — in-wasm ConnectRPC transport + connect-es client (#162)
- folder drill-down, breadcrumb & download in the volume Files tab (#161)
- Delta-log visualizations — min/max boxes + rich action rows (#160)
- *(editor)* reusable Monaco editor package for the volumes integration (#149)
- volume files/browsing seam + read-only wasm backend (#148)
- in-browser wasm runner for the Delta log explorer (reconciled + actions) (#137)
- Delta-log explorer tab in Table detail (log-query seam scaffold) (#134)
- migrate from npm to bun (#82)
- add registered models + model versions API (#148) (#76)
- polish the catalog explorer — app shell, resizable sidebar, detail tabs, and console styling (#72)
- [**breaking**] migrate proto runtime from prost to buffa (supersedes #1) (#53)
- extract the UC Delta v1 API into the olai-uc-delta-api crate (#37)
- in-browser wasm query engine for table previews (#23) (#27)
- ABAC /policies endpoint (Databricks Policies API) (#22)
- query preview seam (#21)
- split server into its own CLI + bundle the web UI (headwaters parity) (#19)
- carve in shared UI packages + @open-lakehouse/unity-catalog (#17)
- Open Sharing Agent + AgentSkill resources (v0alpha1) (#227)
- track metric-view view_dependencies derived from the definition (#225)
- align managed storage paths with UC reference, separate from external (#217)
- require resolvable managed storage location for catalogs (#211)
- Open Sharing volume & agent-skill surfaces + generated sharing codegen (#119) (#204)
- first-class metric-view table type + view_definition (#196) (#198)
- add managed-table staging flow (staging-tables API + CreateTable) (#175)
- tag policy & entity-tag-assignment clients via generated aggregate (#169)
- Delta catalog-managed commits coordinator (server + Postgres) (#158) (#161)
- align enum wire format with UC API and validate API coverage (#141) (#150)
- extend Delta Sharing server with providers and side-by-side support (#31) (#146)
- migrate to buoyant_kernel and inline delta_kernel integration (#126)
- use shared codegen crate/cli (#117)
- napi-rs v3, code generation improvements, and proto annotation cleanup (#116)
- implement temporary credential vending with least-privilege downscoping (#115)
- simplify codegen and prepare for external use. (#103)
- Functions API surface (UDFs in Unity Catalog) (#85) (#97)
- dedicated error types for UC clients (#16) (#67)
- Enhance generated code with protobuf documentation and architecture improvements (#62)
- extend node client generation (#59)
- list builders with into_stream (#53)
- generate top level python client (#47)
- next gen codegen (#42)
- integration test framework (#36)
- use RequestBuilders + IntoFuture to simplify APIs (#33)
- volumes API (#27)
- cleaner server / client / common separation (#19)
- object store backed by unity vended credential (#18)
- improve client generation and implementation (#15)
- extend node client methods (#10)
- node client (#9)

### Changed

- [**breaking**] move Open Sharing and the shares/recipients/providers APIs to distributary (#257)
- *(wasm)* isolate query-wasm + olai-delta-df into a standalone wasm/ workspace (#182) (#187)
- *(just)* split the root justfile into task modules (#147)
- *(log-query)* drop vestigial fixed-logical-name SQL from the log seam (#139)
- *(acceptance)* [**breaking**] replace journey framework with an API-coverage conformance battery (#64)
- migrate trestle codegen to the nested co-located config (#3)
- generate Resource/ObjectLabel enums from google.api.resource annotations (#104)
- remove AxumPath/AxumQuery variants from common::Error (#71)
- remove Info suffix from resource types (#56)
- separate delta-sharing (#50)
- split out client crate (#25)

### Documentation

- *(node)* add UI architecture for state, seams and composition (#222)

### Fixed

- *(query-wasm)* stop doubled _delta_log paths in the wasm resolver (#157)
- *(query)* survive StrictMode remount so preview/log grids fill on first view (#146)
- *(data-grid)* flush virtualizer when the grid mounts after the stream ends (#145)
- defer wasm preview/log-query run start to mount effect (#144)
- *(models)* [**breaking**] flatten registered-model & model-version create bodies (#78)
- *(functions)* [**breaking**] wrap CreateFunction body in a function_info envelope (#75)
- pin internal path-dep versions on the publish=false glue crates (#61)
- unblock node CI unit tests and spell-check (#136)
- address generated code quality issues from proto-gen review (#107)
- emit correct Python class names and add docs with code examples (#63)
- node build (#39)

## [0.0.8](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.7...olai-uc-server-v0.0.8) - 2026-10-30

### Added

- [**breaking**] align Unity Catalog protos with the Databricks API reference (#251)
- *(node)* publish-ready builds and DESIGN.md contracts for the UI packages (#209) (#216)
- *(node)* [**breaking**] publish the UC Node and TS clients to GitHub Packages (#208) (#214)

### Changed

- [**breaking**] move Open Sharing and the shares/recipients/providers APIs to distributary (#257)
- [**breaking**] adopt trestle credential-vending crates (#247) (#255)
- *(sharing)* [**breaking**] decouple Open Sharing from the Unity Catalog crates (#246)
- *(credentials)* extract storage credential vending into olai-uc-credentials (#228) (#238)

### Documentation

- *(node)* add UI architecture for state, seams and composition (#222)

## [0.0.7](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.6...olai-uc-server-v0.0.7) - 2026-07-26

### Fixed

- ui-fingerprint (#196)

## [0.0.6](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.5...olai-uc-server-v0.0.6) - 2026-07-26

### Added

- standalone Files API crate (embeddable + standalone) + co-locate server Dockerfile (#188)
- *(release)* commit-driven Changesets pipeline for JS packages (dormant) (#183)

### Changed

- *(wasm)* isolate query-wasm + olai-delta-df into a standalone wasm/ workspace (#182) (#187)

## [0.0.5](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.4...olai-uc-server-v0.0.5) - 2026-07-26

### Fixed

- server docker build (#180)

## [0.0.4](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.3...olai-uc-server-v0.0.4) - 2026-07-26

### Added

- forward trusted identity header to upstream UC vends (#178)
- storage byte-proxy — wasm client, reverse-proxy auth, CORS docs (#172)
- same-origin storage byte-proxy — server-side (#163) (#166)
- *(query-wasm)* volume-files write path — in-wasm ConnectRPC transport + connect-es client (#162)
- folder drill-down, breadcrumb & download in the volume Files tab (#161)
- Delta-log visualizations — min/max boxes + rich action rows (#160)
- *(editor)* reusable Monaco editor package for the volumes integration (#149)
- volume files/browsing seam + read-only wasm backend (#148)
- make ContextExtractor async for path-segment-derived contexts (#142) (#143)
- make the Delta router state-agnostic and host-composable (#135) (#140)
- in-browser wasm runner for the Delta log explorer (reconciled + actions) (#137)
- Delta-log explorer tab in Table detail (log-query seam scaffold) (#134)

### Changed

- *(just)* split the root justfile into task modules (#147)
- *(log-query)* drop vestigial fixed-logical-name SQL from the log seam (#139)

### Documentation

- move trait reference to rustdoc; repair pruned site links (#105)

### Fixed

- *(query-wasm)* stop doubled _delta_log paths in the wasm resolver (#157)
- *(query)* survive StrictMode remount so preview/log grids fill on first view (#146)
- *(data-grid)* flush virtualizer when the grid mounts after the stream ends (#145)
- defer wasm preview/log-query run start to mount effect (#144)

## [0.0.3](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.2...olai-uc-server-v0.0.3) - 2026-07-16

### Changed

- [**breaking**] drop the undeveloped gRPC feature + fix crate README publishing (#101)

## [0.0.2](https://github.com/open-lakehouse/mangrove/compare/olai-uc-server-v0.0.1...olai-uc-server-v0.0.2) - 2026-07-16

### Fixed

- ui fingerprint (#97)

## [0.0.1](https://github.com/open-lakehouse/mangrove/releases/tag/olai-uc-server-v0.0.1) - 2026-07-12

### Added

- adopt olai-store SqlStore/PgStore, inline credential secrets (#46)
- expose the Delta log as queryable tables (#42)
- route authorization through one DeltaAction port hook (#33) (#38)
- extract the UC Delta v1 API into the olai-uc-delta-api crate (#37)
- rest UI wasm seed (#30)
- in-browser wasm query engine for table previews (#23) (#27)
- ABAC /policies endpoint (Databricks Policies API) (#22)
- query preview seam (#21)
- split server into its own CLI + bundle the web UI (headwaters parity) (#19)
- Open Sharing Agent + AgentSkill resources (v0alpha1) (#227)
- track metric-view view_dependencies derived from the definition (#225)
- *(managed)* support managed Delta tables on local file:// storage (#222)
- embedded SQLite backend, managed storage_root validation, and Azurite support (#218)
- align managed storage paths with UC reference, separate from external (#217)
- use GUID-based storage paths for managed volumes (#216)
- require resolvable managed storage location for catalogs (#211)
- support local file:// paths for object stores (#206)
- Open Sharing volume & agent-skill surfaces + generated sharing codegen (#119) (#204)
- first-class metric-view table type + view_definition (#196) (#198)
- delta v1 client surface (#186)
- catalog managed tables via DRC (#181)
- add the /delta/v1 Delta REST API (managed tables + commits) (#180)
- add managed-table staging flow (staging-tables API + CreateTable) (#175)
- tag policy & entity-tag-assignment clients via generated aggregate (#169)
- add Entity Tag Assignments API (tags as associations) (#167)
- add Tag Policies API for governed tag definitions (#166)
- Delta catalog-managed commits coordinator (server + Postgres) (#158) (#161)
- envelope-encrypt secrets at rest with KEK rotation and a credential-vending cache (#157)
- extend Delta Sharing server with providers and side-by-side support (#31) (#146)
- migrate to buoyant_kernel and inline delta_kernel integration (#126)
- use shared codegen crate/cli (#117)
- napi-rs v3, code generation improvements, and proto annotation cleanup (#116)
- implement temporary credential vending with least-privilege downscoping (#115)
- simplify codegen and prepare for external use. (#103)
- Functions API surface (UDFs in Unity Catalog) (#85) (#97)
- Enhance generated code with protobuf documentation and architecture improvements (#62)
- extend node client generation (#59)
- list builders with into_stream (#53)
- next gen codegen (#42)
- use RequestBuilders + IntoFuture to simplify APIs (#33)
- volumes API (#27)
- cleaner server / client / common separation (#19)
- object store backed by unity vended credential (#18)
- improve client generation and implementation (#15)
- kernel engine via uc object store registry

### Build

- *(deps)* bump to DataFusion 54 + delta-rs olai/main (#11)

### Changed

- consolidate storage abstractions on olai-store 0.0.6 (#48)
- move FromRequestParts impl out of api module (#137) (#143)
- move ResourceStore/SecretManager traits to common (#127) (#140)
- dedup error->IntoResponse mapping and finish AxumPath removal (#128) (#134)
- generate Resource/ObjectLabel enums from google.api.resource annotations (#104)
- remove AxumPath/AxumQuery variants from common::Error (#71)
- remove Info suffix from resource types (#56)
- separate delta-sharing (#50)
- split out client crate (#25)
- improve crate structure (#21)
- more server movement (#20)
- split server into separate crate (#17)

### Documentation

- drive UC datafusion example from query references (#171)
- fix codegen/crate drift and improve agent-friendliness (#132)

### Fixed

- make getConfig capability-driven and negotiate protocol version (#31) (#41)
- make updateTable/createTable atomicity expressible in the port (#32, #34, #35) (#39)
- silence dead-code clippy errors failing CI (#4)
- *(managed)* adopt staging table-id on create across all backends (#221)
- align object_label PG enum with Rust ObjectLabel (#168)
- correct authorization filtering and harden credential vending (#131)
- address generated code quality issues from proto-gen review (#107)
- emit correct Python class names and add docs with code examples (#63)
