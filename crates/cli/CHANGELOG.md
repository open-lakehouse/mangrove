# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.5](https://github.com/open-lakehouse/mangrove/compare/olai-uc-cli-v0.0.4...olai-uc-cli-v0.0.5) - 2026-12-21

### Added

- *(handlers)* [**breaking**] add CatalogDoesNotExist and SchemaDoesNotExist errors (#396)

### Fixed

- reject privileges that don't apply to the securable (#401)

## [0.0.3](https://github.com/open-lakehouse/mangrove/compare/olai-uc-cli-v0.0.2...olai-uc-cli-v0.0.3) - 2026-11-16

### Fixed

- send open_grant_form's A2UI resource only to MCP Apps clients (#373)

## [0.0.2](https://github.com/open-lakehouse/mangrove/compare/olai-uc-cli-v0.0.1...olai-uc-cli-v0.0.2) - 2026-11-16

### Fixed

- answer OK on uc mcp serve's /health (#368)
