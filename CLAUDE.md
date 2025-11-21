# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build and Run Commands

```bash
# Build the project in release mode
cargo build --release

# Run the binary
./target/release/prompt-inspector

# Install globally to ~/.cargo/bin
cargo install --path .

# Run directly with cargo
cargo run -- --help
cargo run -- --limit 10 --reverse
```

## Architecture

This is a single-file Rust CLI application that reads and displays Claude Code prompt history.

### Data Flow

1. **Input**: Reads `~/.claude/history.jsonl` (JSON Lines format)
   - Each line is a separate JSON object representing one prompt
   - Key fields: `display` (prompt text), `timestamp` (milliseconds), `project` (directory path), `pastedContents` (map)

2. **Processing**:
   - Deserializes JSON lines into `ClaudePrompt` structs
   - Converts to internal `Prompt` representation
   - Applies filters (project path substring matching)
   - Sorts and limits results

3. **Output**: Two formatters render to stdout
   - `display_text_format()`: Human-readable with separators
   - `display_markdown_format()`: Markdown with code blocks

### Key Design Decisions

- **Project filtering** uses substring matching (`contains()`), not exact path matching, so filtering for "my-app" will match "/path/to/my-app"
- **Timestamp format**: Input is Unix milliseconds, output is local time formatted as "YYYY-MM-DD HH:MM:SS"
- **No database/persistence**: Reads directly from Claude Code's JSONL file on each run
- **Error handling**: Uses `anyhow::Result` for propagating errors with context

### Code Structure

- **CLI parsing**: `clap` with derive macros (`Args` struct)
- **Data models**: `ClaudePrompt` (deserialize) → `Prompt` (internal)
- **Main flow**: Parse args → Load & filter → Sort & limit → Display
- **Output formats**: Implemented as separate functions, selected via enum

## Testing the Application

Since this reads from `~/.claude/history.jsonl`, test with your actual Claude Code history:

```bash
# View last 5 prompts
./target/release/prompt-inspector --limit 5 --reverse

# Test project filtering
./target/release/prompt-inspector --project "prompt-inspector"

# Test markdown output
./target/release/prompt-inspector --limit 3 --format markdown
```

If you need to test with sample data, create a test JSONL file with this format:
```json
{"display":"Test prompt","pastedContents":{},"timestamp":1700000000000,"project":"/path/to/project"}
```
