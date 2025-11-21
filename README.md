# Prompt Inspector

A command-line utility to retrieve and inspect prompt history from Claude Code.

## Features

- ✅ Retrieve prompts from Claude Code
- ✅ Filter prompts by project
- ✅ Limit number of results
- ✅ Sort chronologically (oldest first) or reverse (newest first)
- ✅ Output in plain text or markdown format

## Installation

### Build from source

```bash
cargo build --release
```

The binary will be located at `./target/release/prompt-inspector`.

### Install globally

```bash
cargo install --path .
```

This will install the binary to `~/.cargo/bin/prompt-inspector`.

## Usage

### Basic Commands

View all Claude Code prompts:
```bash
prompt-inspector
```

View last 10 prompts (newest first):
```bash
prompt-inspector --limit 10 --reverse
```

View prompts for a specific project:
```bash
prompt-inspector --project "your-project-name"
```

Output in markdown format:
```bash
prompt-inspector --format markdown
```

### Options

- `-f, --format <FORMAT>` - Output format (`text` or `markdown`, default: `text`)
- `-p, --project <PROJECT>` - Filter by project path
- `-l, --limit <LIMIT>` - Limit number of results
- `-r, --reverse` - Show prompts from newest to oldest
- `-h, --help` - Display help information

### Examples

Get the last 5 prompts from a specific project in markdown:
```bash
prompt-inspector --project "my-app" --limit 5 --reverse --format markdown
```

View all prompts from the current project directory:
```bash
prompt-inspector --project "$(basename $PWD)"
```

## Data Locations

Claude Code stores prompt history in:
```
~/.claude/history.jsonl
```

Each line contains a JSON object with:
- `display` - The prompt text
- `pastedContents` - Any pasted content (file contents, etc.)
- `timestamp` - Unix timestamp in milliseconds
- `project` - The project directory path

## Development

### Prerequisites
- Rust 1.70 or later

### Dependencies
- `clap` - Command-line argument parsing
- `serde` / `serde_json` - JSON parsing for Claude Code history
- `chrono` - Timestamp formatting
- `anyhow` - Error handling
- `dirs` - Home directory detection

### Project Structure
```
prompt-inspector/
├── src/
│   └── main.rs         # Main application code
├── Cargo.toml          # Dependencies and package metadata
└── README.md           # Documentation
```

## Licence
MIT
