# CLAUDE.md - AI Assistant Guide to Codex CLI

**Last Updated:** November 2025
**Purpose:** Comprehensive guide for AI assistants working with the Codex CLI codebase

---

## Table of Contents

1. [Introduction](#introduction)
2. [Repository Overview](#repository-overview)
3. [Directory Structure](#directory-structure)
4. [Technology Stack](#technology-stack)
5. [Development Setup](#development-setup)
6. [Development Workflow](#development-workflow)
7. [Testing Strategy](#testing-strategy)
8. [Code Conventions](#code-conventions)
9. [CI/CD Pipelines](#cicd-pipelines)
10. [Common Tasks](#common-tasks)
11. [Security & Sandboxing](#security--sandboxing)
12. [Additional Resources](#additional-resources)

---

## Introduction

**Codex CLI** is a coding agent from OpenAI that runs locally on your computer. This guide is designed to help AI assistants understand the codebase structure, development workflows, and conventions when contributing to or maintaining this project.

### What is Codex?

Codex CLI is a terminal-based coding assistant that:
- Integrates with ChatGPT plans (Plus, Pro, Team, Enterprise)
- Supports Model Context Protocol (MCP) for extensibility
- Provides rich terminal UI using Ratatui
- Implements platform-specific sandboxing for security
- Can run as both an MCP server and client

### Project Status

This project is under **active development** with frequent changes. External contributions are primarily accepted for **bugs and security fixes**. New features require prior discussion and approval via GitHub issues.

---

## Repository Overview

### Architecture

This is a **monorepo** containing:

1. **codex-rs/** - Primary Rust implementation (26 crates)
   - Core business logic, TUI, MCP integration, sandboxing
   - Active development focus

2. **codex-cli/** - Legacy TypeScript/Node.js CLI wrapper
   - Wraps Rust binaries for npm distribution
   - Being superseded by Rust implementation

3. **docs/** - User-facing documentation
4. **.github/** - CI/CD workflows and issue templates
5. **scripts/** - Build and utility scripts

### Key Design Principles

- **Modular**: 26 focused Rust crates vs. monolithic design
- **Protocol-driven**: Separate protocol definitions with TypeScript bindings
- **Security-first**: Platform-specific sandboxing (seccomp, Seatbelt)
- **Async-native**: Heavy use of Tokio for I/O-bound operations
- **TUI-based**: Rich terminal interface using Ratatui + Crossterm

---

## Directory Structure

```
codex/
├── README.md                    # Main project documentation
├── AGENTS.md                    # Rust-specific conventions (read this!)
├── CLAUDE.md                    # This file - AI assistant guide
├── PNPM.md                      # pnpm monorepo guide
├── LICENSE                      # Apache-2.0 license
│
├── codex-rs/                    # Primary Rust codebase
│   ├── Cargo.toml               # Workspace definition (26 crates)
│   ├── justfile                 # Task runner commands
│   ├── clippy.toml              # Clippy configuration
│   ├── rustfmt.toml             # Rustfmt configuration
│   │
│   ├── cli/                     # Binary: Main CLI entry point
│   ├── core/                    # Library: Central business logic
│   ├── tui/                     # Binary + Lib: Terminal UI
│   ├── mcp-server/              # Binary + Lib: MCP server
│   ├── mcp-client/              # Library: MCP client
│   ├── mcp-types/               # Library: MCP type definitions
│   ├── protocol/                # Library: Internal protocol
│   ├── protocol-ts/             # Binary: TS code generation
│   ├── exec/                    # Binary + Lib: Command execution
│   ├── execpolicy/              # Binary + Lib: Execution policies
│   ├── linux-sandbox/           # Binary + Lib: Linux sandboxing
│   ├── chatgpt/                 # Library: ChatGPT integration
│   ├── login/                   # Library: Auth management
│   ├── git-tooling/             # Library: Git operations
│   ├── file-search/             # Binary + Lib: File search
│   ├── apply-patch/             # Binary + Lib: Patch application
│   ├── ansi-escape/             # Library: ANSI handling
│   ├── common/                  # Library: Shared types
│   ├── arg0/                    # Library: Argument handling
│   ├── ollama/                  # Library: Ollama integration
│   ├── process-hardening/       # Library: Security hardening
│   ├── responses-api-proxy/     # Library: API proxy
│   ├── rmcp-client/             # Library: Alternative MCP client
│   └── utils/                   # Utility libraries
│
├── codex-cli/                   # Legacy TypeScript CLI
│   ├── package.json
│   ├── Dockerfile               # Node.js 24-slim container
│   ├── bin/codex.js             # CLI entry point
│   └── vendor/                  # Pre-built binaries
│
├── docs/                        # User documentation
│   ├── getting-started.md       # Installation & basic usage
│   ├── contributing.md          # Development workflow
│   ├── config.md                # Configuration reference (30KB)
│   ├── advanced.md              # MCP, CI mode, tracing
│   ├── authentication.md        # Auth methods
│   ├── sandbox.md               # Security model
│   ├── install.md               # Build from source
│   ├── faq.md                   # Troubleshooting
│   └── [other docs]
│
├── .github/
│   ├── workflows/
│   │   ├── ci.yml               # JavaScript/CLI CI
│   │   ├── rust-ci.yml          # Rust CI (fmt, clippy, tests)
│   │   ├── rust-release.yml     # Multi-platform releases
│   │   ├── cla.yml              # CLA enforcement
│   │   └── codespell.yml        # Spell checking
│   └── ISSUE_TEMPLATE/
│
├── scripts/                     # Utility scripts
├── .devcontainer/               # Dev container config
├── .vscode/                     # VS Code settings
├── package.json                 # Root formatting scripts
├── pnpm-workspace.yaml          # Workspace definition
├── flake.nix                    # Nix dev environment
└── cliff.toml                   # Changelog generation
```

### Key Files to Understand

| File | Purpose |
|------|---------|
| **AGENTS.md** | Rust/codex-rs conventions (MUST READ for Rust work) |
| **codex-rs/Cargo.toml** | Workspace structure, dependencies, lints |
| **codex-rs/core/src/lib.rs** | Core business logic entry point |
| **docs/contributing.md** | Development workflow and PR process |
| **.github/workflows/rust-ci.yml** | CI/CD pipeline |
| **codex-rs/justfile** | Common development tasks |

---

## Technology Stack

### Languages & Runtimes

- **Rust**: Edition 2024, toolchain 1.90+
- **TypeScript/Node.js**: Node 22+ (legacy CLI only)

### Core Rust Dependencies

| Category | Libraries |
|----------|-----------|
| **Async Runtime** | tokio, async-trait, futures, tokio-util |
| **Terminal UI** | ratatui, crossterm, ansi-to-tui, vt100 |
| **HTTP/Network** | reqwest, eventsource-stream |
| **Serialization** | serde, serde_json, toml, toml_edit, ts-rs |
| **Security** | sha1, sha2, base64, zeroize, landlock, seccompiler |
| **Code Analysis** | tree-sitter, regex-lite, pulldown-cmark |
| **CLI & Logging** | clap, tracing, env_logger |
| **Testing** | assert_cmd, insta, wiremock, pretty_assertions |
| **Text Processing** | textwrap, unicode-segmentation |

### Build Tools

- **Package Manager**: pnpm (10.8.1+) for JavaScript/Node.js
- **Task Runner**: just (Rust justfile)
- **Formatter**: rustfmt, Prettier
- **Linter**: clippy with 22 strict rules
- **Snapshot Testing**: cargo-insta
- **Dependency Cleanup**: cargo-shear
- **Changelog**: git-cliff

---

## Development Setup

### Prerequisites

**System Requirements:**
- **macOS**: 12+ (Monterey or later)
- **Linux**: Ubuntu 20.04+ or equivalent
- **Windows**: WSL2 only
- **Rust**: 1.90+ (install via rustup)
- **Node.js**: 22+ (for legacy CLI or docs)
- **pnpm**: 10.8.1+ (`npm install -g pnpm`)

**Recommended Tools:**
```bash
# Install Rust toolchain
rustup component add rustfmt clippy

# Install development tools
cargo install just cargo-insta cargo-shear

# Clone repository
git clone https://github.com/openai/codex.git
cd codex
```

### Initial Build

```bash
# Build Rust workspace
cd codex-rs
cargo build

# Run tests to verify setup
cargo test -p codex-core

# Run Codex locally
cargo run --bin codex -- "explain this codebase"
```

### Nix Development Environment (Optional)

```bash
# Enter Nix development shell with all dependencies
nix develop

# Or use direnv for automatic activation
echo "use flake" > .envrc
direnv allow
```

---

## Development Workflow

### Daily Development

**1. Create a topic branch from main:**
```bash
git checkout main
git pull origin main
git checkout -b feat/your-feature-name
```

**2. Make changes and format code:**
```bash
cd codex-rs

# Format Rust code (no approval needed)
just fmt

# Run for specific crate
cargo fmt -p codex-core -- --config imports_granularity=Item
```

**3. Run tests for changed code:**
```bash
# Test specific crate
cargo test -p codex-tui

# If you modified common, core, or protocol, run full suite
cargo test --all-features
```

**4. Fix linting issues before finalizing:**
```bash
# Fix specific crate (preferred for speed)
just fix -p codex-tui

# Fix entire workspace (if shared crates changed)
just fix
```

**5. Commit changes:**
```bash
git add .
git commit -m "feat: add new feature description"
```

### Pre-PR Checklist

Before opening a pull request, **MUST** run locally:

```bash
# Format check
cargo fmt -- --config imports_granularity=Item --check

# Clippy lints
cargo clippy --tests

# All tests
cargo test --all-features
```

**Failure to run these locally will slow down the review process.**

### Opening a Pull Request

1. **Fill in PR template** with What/Why/How
2. **Ensure branch is up-to-date** with main
3. **All CI checks pass** (green checkmarks)
4. **Sign the CLA** by commenting: `I have read the CLA Document and I hereby sign the CLA`
5. Mark as **Ready for review** only when merge-ready

### Review Process

- One maintainer assigned as primary reviewer
- Squash-and-merge on approval
- **Feature PRs without prior approval may be closed**

---

## Testing Strategy

### Test Organization

```
codex-rs/
├── cli/tests/               # CLI integration tests
├── core/tests/              # Core unit & integration tests
│   ├── common/              # Test fixtures and helpers
│   └── chat_completions/    # Chat-specific tests
├── tui/tests/               # TUI snapshot tests
│   └── snapshots/           # Insta snapshot files
├── exec/tests/              # Execution tests
├── mcp-server/tests/        # MCP server tests
│   └── common/              # MCP test utilities
└── [other crates]/tests/
```

### Testing Frameworks

| Type | Tool | Usage |
|------|------|-------|
| **Unit Tests** | `#[test]` | In-crate tests |
| **Async Tests** | `#[tokio::test]` | Async unit tests |
| **Integration** | `assert_cmd` | CLI behavior testing |
| **Snapshot** | `insta` | UI/output validation |
| **Mocking** | `wiremock` | HTTP service mocking |
| **Assertions** | `pretty_assertions` | Clearer test diffs |

### Running Tests

```bash
# Run all tests
cargo test

# Test specific crate
cargo test -p codex-core

# Test with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Test in release mode
cargo test --release
```

### Snapshot Testing Workflow

**Used extensively in TUI tests to validate rendered output.**

```bash
# Run tests (generates .snap.new files if changed)
cargo test -p codex-tui

# Check what snapshots are pending
cargo insta pending-snapshots -p codex-tui

# Preview a specific snapshot
cargo insta show -p codex-tui path/to/file.snap.new

# Accept all new snapshots (only if you intend to!)
cargo insta accept -p codex-tui

# Install cargo-insta if needed
cargo install cargo-insta
```

### Test Conventions

**From AGENTS.md:**

- Use `pretty_assertions::assert_eq` for clearer diffs
- Import at top of test module: `use pretty_assertions::assert_eq;`
- Snapshot tests via `insta` for UI/text output validation
- Tests may skip when `CODEX_SANDBOX_NETWORK_DISABLED=1` (expected behavior)
- Integration tests skip under Seatbelt when `CODEX_SANDBOX=seatbelt`

---

## Code Conventions

### General Rust Conventions

**See AGENTS.md for detailed Rust conventions. Key highlights:**

#### Formatting

```bash
# Always format after changes (automatic approval)
just fmt

# Or manually
cargo fmt -- --config imports_granularity=Item
```

#### Linting

```bash
# Fix linting issues before finalizing
just fix -p your-crate

# Scope to specific crate for speed
# Only run without -p if you changed shared crates
```

#### String Formatting

- **Always inline variables** into `{}` in `format!` when possible
- **Example**: `format!("Hello {name}")` not `format!("Hello {}", name)`

#### Crate Naming

- Crate names prefixed with `codex-` (e.g., `codex-core`)
- Library crate names use underscores in code (e.g., `codex_core`)

### TUI-Specific Conventions

**See AGENTS.md and codex-rs/tui/styles.md for full TUI guidelines.**

#### Styling with Ratatui

```rust
// ✅ GOOD: Use Stylize trait helpers
vec!["  └ ".into(), "M".red(), " ".dim(), "file.rs".dim()]

// ✅ GOOD: Chaining styles
url.cyan().underlined()

// ✅ GOOD: Simple conversions
"text".into()  // when type is obvious

// ❌ AVOID: Manual Style construction
Span::styled("text", Style::default().fg(Color::Red))

// ❌ AVOID: Hardcoded white
"text".white()  // Use default foreground instead
```

#### Text Wrapping

```rust
// Plain strings
use textwrap::wrap;
let wrapped = wrap(&text, width);

// Ratatui Lines
use crate::wrapping::{word_wrap_lines, word_wrap_line};
let wrapped = word_wrap_line(&line, width);

// Indentation
use textwrap::Options as RtOptions;
let options = RtOptions::new(width)
    .initial_indent("  ")
    .subsequent_indent("    ");
```

#### Line Prefixing

```rust
use crate::line_utils::prefix_lines;
let prefixed = prefix_lines(&lines, "  ", Some("• "));
```

### Clippy Rules (22 Strict Lints)

**From Cargo.toml workspace.lints.clippy (all deny):**

- `expect_used`, `unwrap_used`, `panic` - No unwrap/expect in production
- `manual_filter`, `manual_find`, `manual_flatten`, `manual_map` - Use iterators properly
- `needless_borrow`, `redundant_clone` - Avoid unnecessary allocations
- `trivially_copy_pass_by_ref` - Pass small types by value
- `large_futures` - Avoid large async block sizes
- `large_stack_frames` - Keep stack usage reasonable

### Security Constraints

**CRITICAL: Never modify or circumvent these:**

- `CODEX_SANDBOX_NETWORK_DISABLED_ENV_VAR` or `CODEX_SANDBOX_ENV_VAR`
- Code relying on `CODEX_SANDBOX_NETWORK_DISABLED=1` is intentional
- Tests checking `CODEX_SANDBOX=seatbelt` are also intentional
- These exist to handle sandbox limitations gracefully

---

## CI/CD Pipelines

### GitHub Actions Workflows

#### **ci.yml** - JavaScript/CLI Pipeline

**Triggers**: `pull_request`, `push` to main

**Jobs**:
1. Setup pnpm + Node.js 22
2. Install dependencies (`pnpm install --frozen-lockfile`)
3. Build npm package (`build_npm_package.py`)
4. Validate README (ASCII, table of contents)
5. Upload artifacts (codex-npm.tgz)

#### **rust-ci.yml** - Rust Pipeline (Main)

**Triggers**: `pull_request`, `push` to main, `workflow_dispatch`

**Change Detection**: Only runs if `codex-rs/**` or `.github/**` changed

**Jobs**:
1. **changed**: Path-based change detection
2. **general**:
   - `cargo fmt -- --check`
   - Verify mcp-types codegen is up-to-date
3. **cargo_shear**: Detect unused dependencies
4. **clippy**: Lint checks (`cargo clippy --tests`)
5. **test**: Run test suite (`cargo test --all-features`)
6. **Platform Tests**: macOS, Linux (x86_64, arm64)

**Platforms Tested**:
- macOS (latest)
- Linux (x86_64, aarch64)

#### **rust-release.yml** - Release Pipeline

**Triggers**: Git tags matching `rust-v*.*.*`

**Steps**:
1. Validate tag matches `Cargo.toml` version
2. Build for multiple platforms (matrix strategy)
3. Create GitHub Release with binaries
4. Generate SHA256 checksums

**Supported Platforms**:
```
- x86_64-apple-darwin
- aarch64-apple-darwin
- x86_64-unknown-linux-musl
- aarch64-unknown-linux-musl
```

#### **cla.yml** - CLA Enforcement

Enforces Contributor License Agreement signing on all PRs.

#### **codespell.yml** - Spell Checking

Validates spelling in documentation and code comments.

---

## Common Tasks

### Quick Reference

| Task | Command |
|------|---------|
| **Format code** | `just fmt` (in codex-rs/) |
| **Fix linting** | `just fix -p codex-tui` |
| **Run tests** | `cargo test -p codex-core` |
| **Build release** | `cargo build --release` |
| **Run Codex** | `cargo run --bin codex -- "prompt"` |
| **Check snapshots** | `cargo insta pending-snapshots -p codex-tui` |
| **Accept snapshots** | `cargo insta accept -p codex-tui` |
| **Preview snapshot** | `cargo insta show -p codex-tui path.snap.new` |
| **Install insta** | `cargo install cargo-insta` |
| **Clean build** | `cargo clean` |
| **Update deps** | `cargo update` |
| **Check unused deps** | `cargo shear` (install via `cargo install cargo-shear`) |

### Development Commands (from justfile)

```bash
cd codex-rs

# Format all Rust code
just fmt

# Fix clippy issues (scoped to crate)
just fix -p codex-core

# Fix entire workspace
just fix
```

### Working with Crates

```bash
# Add dependency to specific crate
cd codex-rs/core
cargo add serde --features derive

# Build specific crate
cargo build -p codex-core

# Run binary from crate
cargo run -p codex-cli --bin codex -- "hello"

# Check crate locally
cargo check -p codex-tui
```

### Release Process (Admins Only)

```bash
# Ensure on main with no local changes
git checkout main
git pull origin main

# Set version and create release
VERSION=0.2.0
./codex-rs/scripts/create_github_release.sh "$VERSION"

# This will:
# 1. Update Cargo.toml version
# 2. Create commit with tag rust-v0.2.0
# 3. Push to GitHub
# 4. Trigger release workflow
# 5. Generate GitHub Release

# After release builds complete:
# 1. Uncheck "pre-release" box on GitHub Release
# 2. Update Homebrew formula (PR to homebrew-core)
```

---

## Security & Sandboxing

### Sandbox Environment Variables

**CRITICAL - DO NOT MODIFY:**

```bash
# Set when running in sandbox (network disabled)
CODEX_SANDBOX_NETWORK_DISABLED=1

# Set when running under Seatbelt
CODEX_SANDBOX=seatbelt
```

**Why These Exist:**

- You (AI assistant) operate in a sandbox with network restrictions
- Existing code uses these to gracefully skip tests that can't run
- Integration tests may need to spawn their own sandbox, so they can't run *under* sandbox
- **Never remove or circumvent these checks**

### Platform-Specific Sandboxing

| Platform | Technology | Implementation |
|----------|------------|----------------|
| **Linux** | seccomp + landlock | `codex-rs/linux-sandbox/` |
| **macOS** | Seatbelt | `/usr/bin/sandbox-exec` |
| **Windows** | WSL2 required | Uses Linux sandboxing |

**See docs/platform-sandboxing.md for details.**

### Security Best Practices

- Never use `unwrap()` or `expect()` in production code (clippy enforces)
- Use `zeroize` for sensitive data (passwords, keys)
- Validate all user input
- Use `?` operator for error propagation
- Prefer safe Rust (avoid `unsafe` without justification)

### Reporting Security Issues

**Email**: security@openai.com (DO NOT open public issues)

---

## Additional Resources

### Essential Documentation

| Document | Purpose |
|----------|---------|
| **README.md** | Project overview, installation, basic usage |
| **AGENTS.md** | Rust-specific conventions (MUST READ) |
| **PNPM.md** | pnpm monorepo configuration guide |
| **docs/contributing.md** | Development workflow, PR process |
| **docs/getting-started.md** | Installation, CLI usage, examples |
| **docs/config.md** | Configuration reference (30KB) |
| **docs/advanced.md** | MCP, CI mode, tracing |
| **docs/sandbox.md** | Security model |
| **docs/install.md** | Build from source |
| **docs/faq.md** | Troubleshooting |
| **codex-rs/tui/styles.md** | TUI styling conventions |

### External Links

- **Repository**: https://github.com/openai/codex
- **Releases**: https://github.com/openai/codex/releases
- **Issues**: https://github.com/openai/codex/issues
- **Discussions**: https://github.com/openai/codex/discussions
- **Ratatui Docs**: https://ratatui.rs/
- **Tokio Docs**: https://tokio.rs/
- **MCP Specification**: https://modelcontextprotocol.io/

### Getting Help

1. **Read the docs first**: Check docs/ directory
2. **Search existing issues**: https://github.com/openai/codex/issues
3. **Open a discussion**: For questions and ideas
4. **Report bugs**: Via GitHub issues (bugs only, not features)
5. **Security issues**: Email security@openai.com

---

## Contribution Philosophy

> **"At the moment, we only plan to prioritize reviewing external contributions for bugs or security fixes."**
>
> — docs/contributing.md

### Before Contributing Features

1. **Open an issue** proposing the feature
2. **Get approval** from OpenAI team member
3. **Wait for confirmation** before writing code
4. **Contributions without approval may be closed**

### What Gets Accepted

✅ **YES**: Bug fixes, security fixes, documentation improvements
❌ **NO**: New features without prior discussion and approval

### Community Values

- **Be kind and inclusive** - Respect others
- **Assume good intent** - Written communication is hard
- **Teach & learn** - Help improve understanding

---

## Appendix: Crate Dependency Graph

```
cli (binary) → Main entry point
├── tui (binary + lib) → Terminal UI
│   └── core → Central logic
├── exec (binary + lib) → Command execution
│   └── core
└── chatgpt → Auth integration

core (lib) → Central business logic
├── file-search → File searching
├── git-tooling → Git operations
├── apply-patch → Patch application
├── login → Authentication
├── mcp-client → MCP client
├── rmcp-client → Alt MCP client
├── protocol → Internal protocol
└── exec → Execution

mcp-server (binary + lib) → Run as MCP server
└── mcp-client

protocol (lib) → Protocol definitions
└── mcp-types → MCP types (code-generated)

Utilities:
- common → Shared types
- ansi-escape → ANSI handling
- arg0 → Argument handling
- linux-sandbox → Linux sandboxing
- process-hardening → Security
- responses-api-proxy → API proxy
- utils/* → Misc utilities
```

---

**End of CLAUDE.md**

For Rust-specific conventions, see **AGENTS.md**.
For user documentation, see **docs/**.
For contribution guidelines, see **docs/contributing.md**.
