# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.10](https://github.com/open-lakehouse/mangrove/compare/unity-catalog-client-v0.0.9...unity-catalog-client-v0.0.10) - 2026-12-21

### Fixed

- reject privileges that don't apply to the securable (#401)

## [0.0.9](https://github.com/open-lakehouse/mangrove/compare/unity-catalog-client-v0.0.8...unity-catalog-client-v0.0.9) - 2026-11-15

### Added

- an IdentityHost over the SCIM API (#356)

## [0.0.8](https://github.com/open-lakehouse/mangrove/compare/unity-catalog-client-v0.0.7...unity-catalog-client-v0.0.8) - 2026-11-15

### Added

- manage grants from a Permissions tab (#351)

## [0.0.7](https://github.com/open-lakehouse/mangrove/compare/unity-catalog-client-v0.0.6...unity-catalog-client-v0.0.7) - 2026-11-15

### Added

- grants API and the generated authorization vocabulary (#343)

## [0.0.6](https://github.com/open-lakehouse/mangrove/compare/unity-catalog-client-v0.0.5...unity-catalog-client-v0.0.6) - 2026-11-13

### Fixed

- scope optimistic deletes and purge stale caches (#308)

## [0.0.5](https://github.com/open-lakehouse/mangrove/compare/unity-catalog-client-v0.0.4...unity-catalog-client-v0.0.5) - 2026-11-10

### Build

- build on @open-lakehouse/host 0.0.2 (#304)

## [0.0.4](https://github.com/open-lakehouse/mangrove/compare/unity-catalog-client-v0.0.3...unity-catalog-client-v0.0.4) - 2026-11-09

### Added

- *(node)* publish the Unity Catalog UI packages (#298)
- fall back to the @open-lakehouse/host binding (#296)

## [0.0.3](https://github.com/open-lakehouse/mangrove/compare/unity-catalog-client-v0.0.2...unity-catalog-client-v0.0.3) - 2026-10-31

### Added

- restore the shares, recipients and providers models (#264)

## [0.0.2](https://github.com/open-lakehouse/mangrove/compare/unity-catalog-client-v0.0.1...unity-catalog-client-v0.0.2) - 2026-10-30

### Added

- [**breaking**] align Unity Catalog protos with the Databricks API reference (#251)
- *(node)* publish-ready builds and DESIGN.md contracts for the UI packages (#209) (#216)

### Changed

- [**breaking**] move Open Sharing and the shares/recipients/providers APIs to distributary (#257)
