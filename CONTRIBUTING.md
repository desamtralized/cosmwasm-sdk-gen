# Contributing to CosmWasm SDK Generator

Thank you for your interest in contributing to the CosmWasm SDK Generator! This document provides guidelines and information for contributors.

## Getting Started

### Prerequisites

- Rust 1.65.0 or higher
- Basic understanding of Rust procedural macros
- Familiarity with CosmWasm smart contracts
- Experience with blockchain development (helpful but not required)

### Development Setup

1. Clone the repository:
```bash
git clone https://github.com/your-org/cosmwasm-sdk-gen.git
cd cosmwasm-sdk-gen
```

2. Build the project:
```bash
cargo build
```

3. Run tests:
```bash
cargo test
```

4. Test the example:
```bash
cd examples/simple-dex
cargo check
```

## Project Structure

```
cosmwasm-sdk-gen/
├── cosmwasm-sdk-gen/          # Main procedural macro crate
├── cosmwasm-sdk-gen-core/     # Core code generation logic
├── examples/
│   └── simple-dex/           # Example usage
└── docs/                     # Documentation
```

## How to Contribute

### Reporting Bugs

Before creating a bug report, please:

1. Check existing issues to avoid duplicates
2. Ensure you're using the latest version
3. Test with the provided examples

When reporting bugs, include:

- Clear description of the issue
- Minimal reproducible example
- Expected vs actual behavior
- Rust version and target platform
- Relevant error messages or logs

### Suggesting Features

We welcome feature suggestions! Please:

1. Check existing feature requests
2. Describe the use case clearly
3. Explain why it would benefit other users
4. Consider implementation complexity

### Code Contributions

#### Pull Request Process

1. Fork the repository
2. Create a feature branch: `git checkout -b feature/amazing-feature`
3. Make your changes
4. Add tests for new functionality
5. Ensure all tests pass: `cargo test`
6. Update documentation if needed
7. Commit with clear messages
8. Push to your fork
9. Create a Pull Request

#### Coding Standards

- Follow Rust naming conventions
- Use `cargo fmt` for formatting
- Run `cargo clippy` and fix warnings
- Add documentation for public APIs
- Include tests for new functionality

#### Testing Guidelines

- **Unit Tests**: Test individual functions and components
- **Integration Tests**: Test macro expansion and code generation
- **Example Tests**: Ensure examples compile and work correctly

```rust
#[test]
fn test_my_feature() {
    // Arrange
    let input = create_test_input();
    
    // Act
    let result = my_function(input);
    
    // Assert
    assert_eq!(result, expected_output);
}
```

#### Documentation

- Use `///` for public API documentation
- Include examples in doc comments
- Update README.md for major changes
- Add entries to CHANGELOG.md

### Areas for Contribution

#### High Priority
- **Error Handling**: Improve error messages and diagnostics
- **Testing Framework**: Enhance on-chain integration testing
- **Documentation**: More examples and tutorials
- **Performance**: Optimize code generation speed

#### Medium Priority
- **Features**: Additional contract patterns and utilities
- **Templates**: More code generation templates
- **Validation**: Better input validation and error reporting

#### Good First Issues
- **Examples**: New example projects
- **Tests**: Additional test coverage
- **Documentation**: Fix typos, improve clarity
- **Utility Functions**: Helper functions for common tasks

## Development Guidelines

### Procedural Macro Development

When working with macros:

1. Use `syn` for parsing input
2. Use `quote` for generating output
3. Provide clear error messages with `syn::Error`
4. Test macro expansion with `trybuild`

```rust
use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Result};

pub fn expand_my_macro(input: DeriveInput) -> Result<TokenStream> {
    // Validate input
    validate_input(&input)?;
    
    // Generate code
    let expanded = quote! {
        // Generated code here
    };
    
    Ok(expanded)
}
```

### Code Generation Best Practices

1. **Readable Output**: Generated code should be well-formatted
2. **Error Handling**: Provide helpful error messages
3. **Documentation**: Generate docs for generated code
4. **Flexibility**: Support various use cases and patterns

### Testing Strategies

1. **Snapshot Testing**: Compare generated code with expected output
2. **Compilation Testing**: Ensure generated code compiles
3. **Integration Testing**: Test with real CosmWasm contracts
4. **Performance Testing**: Measure generation time for large inputs

## Review Process

### Code Review Criteria

- **Correctness**: Does the code work as intended?
- **Testing**: Are there adequate tests?
- **Documentation**: Is it properly documented?
- **Style**: Does it follow project conventions?
- **Performance**: Is it reasonably efficient?

### Review Timeline

- **Initial Response**: Within 2-3 business days
- **Review Cycles**: Aim for 1-2 rounds of review
- **Merge Timeline**: 1-2 weeks for typical PRs

## Community Guidelines

### Code of Conduct

- Be respectful and inclusive
- Focus on constructive feedback
- Help newcomers learn and contribute
- Acknowledge others' contributions

### Communication

- **GitHub Issues**: Bug reports and feature requests
- **Pull Requests**: Code contributions and discussions
- **Discussions**: General questions and ideas

## Release Process

### Versioning

We follow [Semantic Versioning](https://semver.org/):

- **MAJOR**: Breaking changes
- **MINOR**: New features (backward compatible)
- **PATCH**: Bug fixes (backward compatible)

### Release Checklist

- [ ] Update version numbers
- [ ] Update CHANGELOG.md
- [ ] Run full test suite
- [ ] Update documentation
- [ ] Create release PR
- [ ] Tag release
- [ ] Publish to crates.io

## Getting Help

### Resources

- **Documentation**: Check README.md and examples
- **Issues**: Search existing issues for solutions
- **Code**: Read through the codebase for patterns

### Contact

- **GitHub Issues**: For bugs and feature requests
- **GitHub Discussions**: For questions and general discussion

## Acknowledgments

We appreciate all contributions, whether code, documentation, testing, or feedback. Contributors will be acknowledged in:

- CONTRIBUTORS.md file
- Release notes
- Project documentation

Thank you for helping make CosmWasm SDK Generator better for everyone!