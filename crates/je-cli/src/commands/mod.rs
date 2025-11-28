//! CLI command implementations.

mod build;
mod project;
mod assets;

use anyhow::Result;
use console::style;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::Path;
use std::process::Command;

pub use build::*;
pub use project::*;
pub use assets::*;

use crate::config::CliConfig;
use crate::utils;

/// Create a new project.
pub fn new_project(name: &str, path: Option<&str>, template: &str) -> Result<()> {
    let project_path = path
        .map(|p| std::path::PathBuf::from(p))
        .unwrap_or_else(|| std::path::PathBuf::from(name));

    println!("{} Creating new project '{}'...", style("→").cyan(), name);

    // Check if directory exists
    if project_path.exists() {
        anyhow::bail!("Directory '{}' already exists", project_path.display());
    }

    // Create project structure
    create_project_structure(&project_path, name, template)?;

    println!("{} Project created successfully!", style("✓").green());
    println!();
    println!("  To get started:");
    println!("    {} {}", style("cd").dim(), project_path.display());
    println!("    {} run", style("je").cyan());
    println!();

    Ok(())
}

/// Initialize a project in the current directory.
pub fn init_project(name: Option<&str>) -> Result<()> {
    let current_dir = std::env::current_dir()?;
    let project_name = name
        .map(|n| n.to_string())
        .or_else(|| current_dir.file_name().and_then(|n| n.to_str()).map(|s| s.to_string()))
        .unwrap_or_else(|| "my-game".to_string());

    println!("{} Initializing project '{}'...", style("→").cyan(), project_name);

    // Check if already initialized
    if current_dir.join("je-project.toml").exists() {
        anyhow::bail!("Project already exists in this directory");
    }

    create_project_structure(&current_dir, &project_name, "default")?;

    println!("{} Project initialized!", style("✓").green());
    Ok(())
}

/// Build the game.
pub fn build(target: &str, release: bool, features: &[String]) -> Result<()> {
    ensure_in_project()?;

    let targets = parse_targets(target)?;
    let mode = if release { "release" } else { "debug" };

    println!("{} Building for {} target(s) in {} mode...", 
        style("→").cyan(), 
        targets.len(),
        mode
    );

    for target in &targets {
        build_for_target(target, release, features)?;
    }

    println!("{} Build complete!", style("✓").green());
    Ok(())
}

/// Run the game.
pub fn run(release: bool, args: &[String]) -> Result<()> {
    ensure_in_project()?;

    let mode = if release { "release" } else { "debug" };
    println!("{} Running game in {} mode...", style("→").cyan(), mode);

    let mut cmd = Command::new("cargo");
    cmd.arg("run");
    
    if release {
        cmd.arg("--release");
    }
    
    if !args.is_empty() {
        cmd.arg("--");
        cmd.args(args);
    }

    let status = cmd.status()?;
    
    if !status.success() {
        anyhow::bail!("Game exited with error");
    }

    Ok(())
}

/// Open the editor.
pub fn editor(project: Option<&str>) -> Result<()> {
    let project_path = project
        .map(|p| std::path::PathBuf::from(p))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());

    println!("{} Opening editor for '{}'...", style("→").cyan(), project_path.display());

    // Check if je-editor is installed
    let editor_path = which::which("je-editor").ok();
    
    if let Some(editor) = editor_path {
        let status = Command::new(editor)
            .arg("--project")
            .arg(&project_path)
            .status()?;
        
        if !status.success() {
            anyhow::bail!("Editor exited with error");
        }
    } else {
        // Run from workspace
        println!("{} Editor binary not found, building from source...", style("!").yellow());
        
        let status = Command::new("cargo")
            .arg("run")
            .arg("-p")
            .arg("je-editor")
            .arg("--")
            .arg("--project")
            .arg(&project_path)
            .status()?;
        
        if !status.success() {
            anyhow::bail!("Failed to launch editor");
        }
    }

    Ok(())
}

/// Package the game for distribution.
pub fn package(target: &str, output: &str, debug_symbols: bool) -> Result<()> {
    ensure_in_project()?;

    let targets = parse_targets(target)?;
    let output_dir = std::path::PathBuf::from(output);

    println!("{} Packaging for {} target(s)...", style("→").cyan(), targets.len());

    let pb = ProgressBar::new(targets.len() as u64);
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.cyan} [{bar:40.cyan/dim}] {pos}/{len} {msg}")
        .unwrap()
        .progress_chars("█▓░"));

    for target in &targets {
        pb.set_message(format!("Packaging for {}...", target));
        
        // Build release
        build_for_target(target, true, &[])?;
        
        // Package
        package_for_target(target, &output_dir, debug_symbols)?;
        
        pb.inc(1);
    }

    pb.finish_with_message("Done!");
    
    println!("{} Package created at: {}", style("✓").green(), output_dir.display());
    Ok(())
}

/// Clean build artifacts.
pub fn clean(deps: bool) -> Result<()> {
    println!("{} Cleaning build artifacts...", style("→").cyan());

    let mut cmd = Command::new("cargo");
    cmd.arg("clean");

    let status = cmd.status()?;
    
    if !status.success() {
        anyhow::bail!("Clean failed");
    }

    if deps {
        println!("{} Cleaning dependencies...", style("→").cyan());
        // Remove target directory completely
        if Path::new("target").exists() {
            std::fs::remove_dir_all("target")?;
        }
    }

    println!("{} Clean complete!", style("✓").green());
    Ok(())
}

/// Check project for issues.
pub fn check(fix: bool) -> Result<()> {
    ensure_in_project()?;

    println!("{} Checking project...", style("→").cyan());

    let mut cmd = Command::new("cargo");
    cmd.arg("check");

    let status = cmd.status()?;
    
    if !status.success() {
        anyhow::bail!("Check found issues");
    }

    // Run clippy
    println!("{} Running linter...", style("→").cyan());
    
    let mut cmd = Command::new("cargo");
    cmd.arg("clippy");
    
    if fix {
        cmd.arg("--fix");
        cmd.arg("--allow-dirty");
    }

    let status = cmd.status()?;
    
    if !status.success() && !fix {
        println!("{} Linter found issues. Run with --fix to auto-fix.", style("!").yellow());
    }

    println!("{} Check complete!", style("✓").green());
    Ok(())
}

/// Update engine and dependencies.
pub fn update(engine_version: Option<&str>) -> Result<()> {
    println!("{} Updating dependencies...", style("→").cyan());

    let mut cmd = Command::new("cargo");
    cmd.arg("update");

    let status = cmd.status()?;
    
    if !status.success() {
        anyhow::bail!("Update failed");
    }

    if let Some(version) = engine_version {
        println!("{} Updating engine to version {}...", style("→").cyan(), version);
        // Would update je-engine dependency version in Cargo.toml
    }

    println!("{} Update complete!", style("✓").green());
    Ok(())
}

/// Show project and environment info.
pub fn info() -> Result<()> {
    println!("{}", style("Environment:").bold());
    println!("  Rust version:  {}", get_rust_version());
    println!("  Platform:      {}", std::env::consts::OS);
    println!("  Architecture:  {}", std::env::consts::ARCH);
    println!();

    // Check if in a project
    if let Ok(project) = load_project_manifest() {
        println!("{}", style("Project:").bold());
        println!("  Name:          {}", project.name);
        println!("  Version:       {}", project.version);
        println!("  Engine:        {}", project.engine_version);
    } else {
        println!("{}", style("Not in a JE project directory").dim());
    }

    println!();
    println!("{}", style("Available targets:").bold());
    println!("  windows  - Windows (Vulkan/DX12)");
    println!("  linux    - Linux (Vulkan)");
    println!("  web      - WebAssembly (WebGPU)");

    Ok(())
}

/// Show configuration.
pub fn config_show() -> Result<()> {
    let config = CliConfig::load()?;
    
    println!("{}", style("Configuration:").bold());
    println!("{}", toml::to_string_pretty(&config)?);
    
    Ok(())
}

/// Set a configuration value.
pub fn config_set(key: &str, value: &str) -> Result<()> {
    let mut config = CliConfig::load()?;
    
    match key {
        "default_target" => config.default_target = value.to_string(),
        "parallel_builds" => config.parallel_builds = value.parse()?,
        _ => anyhow::bail!("Unknown configuration key: {}", key),
    }
    
    config.save()?;
    println!("{} Configuration updated!", style("✓").green());
    
    Ok(())
}

/// Reset configuration to defaults.
pub fn config_reset() -> Result<()> {
    let config = CliConfig::default();
    config.save()?;
    println!("{} Configuration reset to defaults!", style("✓").green());
    Ok(())
}

// === Helper functions ===

fn ensure_in_project() -> Result<()> {
    if !Path::new("je-project.toml").exists() && !Path::new("Cargo.toml").exists() {
        anyhow::bail!("Not in a JE project directory. Run 'je init' to create one.");
    }
    Ok(())
}

fn parse_targets(target: &str) -> Result<Vec<String>> {
    match target {
        "all" => Ok(vec!["windows".to_string(), "linux".to_string(), "web".to_string()]),
        "native" => Ok(vec![get_native_target()]),
        _ => Ok(target.split(',').map(|s| s.trim().to_string()).collect()),
    }
}

fn get_native_target() -> String {
    match std::env::consts::OS {
        "windows" => "windows".to_string(),
        "linux" => "linux".to_string(),
        "macos" => "macos".to_string(),
        _ => "linux".to_string(),
    }
}

fn get_rust_version() -> String {
    Command::new("rustc")
        .arg("--version")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".to_string())
}

#[derive(serde::Deserialize)]
struct ProjectManifest {
    name: String,
    version: String,
    engine_version: String,
}

fn load_project_manifest() -> Result<ProjectManifest> {
    let content = std::fs::read_to_string("je-project.toml")?;
    Ok(toml::from_str(&content)?)
}


