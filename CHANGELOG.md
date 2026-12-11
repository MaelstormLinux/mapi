# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project structure
- Core interfaces (Utility, Request, Response, Capability)
- Data contracts (re-exports from mcore)
- Standardized error handling with ErrorCode
- Interface versioning with compatibility checks
- Serialization support (JSON, MessagePack, CBOR, YAML, TOML)
- Schema validation with JSON Schema
- Example utility implementation
- Comprehensive integration tests

## [0.1.0] - 2024-12-11

### Added
- Initial release of mapi
- Utility trait for standardized utility interface
- Request/Response types for inter-utility communication
- Capability system for dynamic discovery
- Versioned interfaces with compatibility checking
- Standardized error codes and messages
- Serialization registry with multiple format support
- Data contracts re-exported from mcore
- Example implementations and tests