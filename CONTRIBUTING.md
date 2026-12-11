# Contributing to mapi

Thank you for your interest in contributing to mapi! This document provides guidelines for contributing to the Maemstorm Common Interface Layer.

## Code of Conduct

This project adheres to the [Contributor Covenant Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code.

## Getting Started

1. Fork the repository
2. Clone your fork: `git clone https://github.com/your-username/mapi.git`
3. Create a branch: `git checkout -b feature/your-feature-name`
4. Make your changes
5. Run tests: `cargo test`
6. Run linting: `cargo clippy`
7. Commit your changes: `git commit -m "feat: your feature description"`
8. Push to your fork: `git push origin feature/your-feature-name`
9. Open a Pull Request

## Development Setup

### Prerequisites

- Rust 2024 edition (see `rust-toolchain.toml`)
- cargo

### Building

```bash
cargo build
```

### Testing

```bash
# Run all tests
cargo test

# Run with verbose output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Run integration tests
cargo test --test integration_tests
```

### Linting

```bash
# Check for common issues
cargo clippy --all-targets --all-features -- -D warnings

# Check formatting
cargo fmt --check
```

### Documentation

```bash
# Build documentation
cargo doc --no-deps --open
```

## Code Style

- Follow Rust 2024 edition conventions
- Use `cargo fmt` for formatting
- Use `cargo clippy` for linting
- Write documentation comments for all public APIs
- Keep functions small and focused
- Prefer explicit types over inference in public APIs

## Commit Messages

Follow [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Formatting changes
- `refactor`: Code restructuring
- `test`: Adding tests
- `chore`: Maintenance tasks

Example:
```
feat(interfaces): add new capability for graph analysis

Add GraphAnalysis capability to support advanced traversal operations.
Closes #123
```

## Pull Request Process

1. Ensure all tests pass
2. Ensure code is formatted and passes clippy
3. Update documentation if needed
4. Add tests for new functionality
5. Link related issues in PR description
6. Request review from maintainers

## Architecture Guidelines

### Adding New Interfaces

1. Define the interface in the appropriate module under `src/interfaces/`
2. Add comprehensive tests
3. Update the module's `mod.rs` to re-export
4. Update `src/lib.rs` if new public types are added
5. Add documentation and examples

### Adding New Data Contracts

1. Data contracts should reuse `mcore` types when possible
2. If new types are needed, add them to `mcore` first
3. Re-export from `mapi::contracts`
4. Ensure serialization compatibility

### Versioning

- Interface versions use semantic versioning
- Breaking changes require major version bump
- Deprecate before removing
- Maintain backward compatibility within major versions

### Error Handling

- Use the standardized `Error` and `ErrorCode` types
- Provide machine-readable codes and human-readable messages
- Don't expose sensitive information in errors
- Mark retryable errors appropriately

## Testing Guidelines

- Write unit tests for each module
- Write integration tests for cross-module functionality
- Test error paths and edge cases
- Use property-based testing where appropriate
- Mock external dependencies

## Documentation

- All public APIs must have documentation comments
- Include examples in documentation
- Update README for user-facing changes
- Keep CHANGELOG updated

## Dependencies

- Minimize dependencies
- Prefer `mcore` types over external crates
- Use stable Rust features
- Justify new dependencies in PR

## Release Process

Maintainers handle releases:

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Create release tag
4. Publish to crates.io

## Questions?

- Open an issue for bugs or feature requests
- Start a discussion for design questions
- Check existing issues before creating new ones

Thank you for contributing to mapi!