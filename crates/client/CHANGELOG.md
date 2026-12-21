# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.16](https://github.com/open-lakehouse/mangrove/compare/olai-uc-client-v0.0.15...olai-uc-client-v0.0.16) - 2026-12-21

### Added

- *(handlers)* [**breaking**] add CatalogDoesNotExist and SchemaDoesNotExist errors (#396)

### Fixed

- send full_name and version in the finalize body (#399)

## [0.0.12](https://github.com/open-lakehouse/mangrove/compare/olai-uc-client-v0.0.11...olai-uc-client-v0.0.12) - 2026-11-15

### Added

- grants API and the generated authorization vocabulary (#343)

## [0.0.7](https://github.com/open-lakehouse/mangrove/compare/olai-uc-client-v0.0.6...olai-uc-client-v0.0.7) - 2026-10-31

### Added

- [**breaking**] per-resource features and clients as handlers (#261) (#268)
- restore the shares, recipients and providers models (#264)
- [**breaking**] feature-gate generated models per resource (#263)

## [0.0.6](https://github.com/open-lakehouse/mangrove/compare/olai-uc-client-v0.0.5...olai-uc-client-v0.0.6) - 2026-10-30

### Added

- [**breaking**] align Unity Catalog protos with the Databricks API reference (#251)

### Changed

- [**breaking**] move Open Sharing and the shares/recipients/providers APIs to distributary (#257)

## [0.0.4](https://github.com/open-lakehouse/mangrove/compare/olai-uc-client-v0.0.3...olai-uc-client-v0.0.4) - 2026-07-26

### Added

- make olai-uc-client wasm-capable via dual transport (Azure-first) (#150)

## [0.0.3](https://github.com/open-lakehouse/mangrove/compare/olai-uc-client-v0.0.2...olai-uc-client-v0.0.3) - 2026-07-16

### Added

- add registered models + model versions API (#148) (#76)
- [**breaking**] migrate proto runtime from prost to buffa (supersedes #1) (#53)

### Changed

- *(acceptance)* [**breaking**] replace journey framework with an API-coverage conformance battery (#64)

### Fixed

- *(models)* [**breaking**] flatten registered-model & model-version create bodies (#78)
- *(functions)* [**breaking**] wrap CreateFunction body in a function_info envelope (#75)
- drop dead acceptance dev-dependency (#60)

## [0.0.2](https://github.com/open-lakehouse/mangrove/compare/olai-uc-client-v0.0.1...olai-uc-client-v0.0.2) - 2026-07-12

### Added

- extract the UC Delta v1 API into the olai-uc-delta-api crate (#37)
- ABAC /policies endpoint (Databricks Policies API) (#22)

### Documentation

- crate READMEs and rustdoc for delta-api, common, client, object-store (#45)
