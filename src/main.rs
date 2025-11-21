use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use clap::Parser;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "prompt-inspector")]
#[command(about = "Retrieve prompt history from Claude Code", long_about = None)]
struct Args {
    /// Output format
    #[arg(short, long, default_value = "text")]
    format: OutputFormat,

    /// Filter by project path
    #[arg(short, long)]
    project: Option<String>,

    /// Limit number of results
    #[arg(short, long)]
    limit: Option<usize>,

    /// Show prompts from newest to oldest
    #[arg(short = 'r', long, default_value_t = false)]
    reverse: bool,
}

#[derive(Debug, Clone)]
enum OutputFormat {
    Text,
    Markdown,
}

impl std::str::FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "text" => Ok(OutputFormat::Text),
            "markdown" | "md" => Ok(OutputFormat::Markdown),
            _ => Err(format!("Invalid format: {}. Use 'text' or 'markdown'", s)),
        }
    }
}

#[derive(Debug, Deserialize)]
struct ClaudePrompt {
    display: String,
    #[serde(rename = "pastedContents")]
    pasted_contents: HashMap<String, String>,
    timestamp: i64,
    project: Option<String>,
}

#[derive(Debug)]
struct Prompt {
    text: String,
    timestamp: i64,
    project: Option<String>,
    has_pasted_content: bool,
}

impl From<ClaudePrompt> for Prompt {
    fn from(cp: ClaudePrompt) -> Self {
        Prompt {
            text: cp.display,
            timestamp: cp.timestamp,
            project: cp.project,
            has_pasted_content: !cp.pasted_contents.is_empty(),
        }
    }
}

fn get_claude_history_path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Could not find home directory")?;
    let history_path = home.join(".claude").join("history.jsonl");

    if !history_path.exists() {
        anyhow::bail!("Claude Code history file not found at {:?}", history_path);
    }

    Ok(history_path)
}

fn load_claude_prompts(project_filter: Option<&String>) -> Result<Vec<Prompt>> {
    let history_path = get_claude_history_path()?;
    let file = File::open(&history_path)
        .context(format!("Failed to open history file at {:?}", history_path))?;
    let reader = BufReader::new(file);

    let mut prompts = Vec::new();

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        let claude_prompt: ClaudePrompt = serde_json::from_str(&line)
            .context(format!("Failed to parse JSON line: {}", line))?;

        if let Some(filter) = project_filter {
            if let Some(ref project) = claude_prompt.project {
                if !project.contains(filter.as_str()) {
                    continue;
                }
            } else {
                continue;
            }
        }

        prompts.push(claude_prompt.into());
    }

    Ok(prompts)
}

fn format_timestamp(timestamp_ms: i64) -> String {
    let datetime = DateTime::from_timestamp_millis(timestamp_ms)
        .unwrap_or_else(|| DateTime::from_timestamp(0, 0).unwrap());
    let local: DateTime<Local> = datetime.into();
    local.format("%Y-%m-%d %H:%M:%S").to_string()
}

fn format_project(project: &Option<String>) -> String {
    match project {
        Some(p) => {
            if let Some(name) = p.split('/').last() {
                name.to_string()
            } else {
                p.clone()
            }
        }
        None => "N/A".to_string(),
    }
}

fn display_text_format(prompts: &[Prompt]) {
    for (idx, prompt) in prompts.iter().enumerate() {
        println!("─────────────────────────────────────────────────────────");
        println!("Prompt #{}", idx + 1);
        println!("Time: {}", format_timestamp(prompt.timestamp));
        println!("Project: {}", format_project(&prompt.project));
        if prompt.has_pasted_content {
            println!("Contains pasted content: Yes");
        }
        println!();
        println!("{}", prompt.text);
        println!();
    }
    println!("─────────────────────────────────────────────────────────");
    println!("Total prompts: {}", prompts.len());
}

fn display_markdown_format(prompts: &[Prompt]) {
    println!("# Prompt History\n");

    for (idx, prompt) in prompts.iter().enumerate() {
        println!("## Prompt #{}\n", idx + 1);
        println!("- **Time:** {}", format_timestamp(prompt.timestamp));
        println!("- **Project:** {}", format_project(&prompt.project));
        if prompt.has_pasted_content {
            println!("- **Contains pasted content:** Yes");
        }
        println!();
        println!("```");
        println!("{}", prompt.text);
        println!("```\n");
    }

    println!("---");
    println!("**Total prompts:** {}", prompts.len());
}

fn main() -> Result<()> {
    let args = Args::parse();

    let mut prompts = load_claude_prompts(args.project.as_ref())?;

    if args.reverse {
        prompts.reverse();
    }

    if let Some(limit) = args.limit {
        prompts.truncate(limit);
    }

    if prompts.is_empty() {
        println!("No prompts found.");
        return Ok(());
    }

    match args.format {
        OutputFormat::Text => display_text_format(&prompts),
        OutputFormat::Markdown => display_markdown_format(&prompts),
    }

    Ok(())
}
