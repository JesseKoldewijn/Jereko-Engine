//! Build command implementations.

use anyhow::Result;
use console::style;
use std::path::Path;
use std::process::Command;

/// Build for a specific target.
pub fn build_for_target(target: &str, release: bool, features: &[String]) -> Result<()> {
    println!("  {} Building for {}...", style("→").dim(), target);

    let rust_target = match target {
        "windows" => "x86_64-pc-windows-msvc",
        "linux" => "x86_64-unknown-linux-gnu",
        "web" => "wasm32-unknown-unknown",
        other => other, // Allow passing raw target triples
    };

    let mut cmd = Command::new("cargo");
    cmd.arg("build");
    cmd.arg("--target").arg(rust_target);

    if release {
        cmd.arg("--release");
    }

    if !features.is_empty() {
        cmd.arg("--features").arg(features.join(","));
    }

    let status = cmd.status()?;

    if !status.success() {
        anyhow::bail!("Build failed for target: {}", target);
    }

    // For web builds, run wasm-bindgen
    if target == "web" {
        post_process_wasm(release)?;
    }

    Ok(())
}

/// Package for a specific target.
pub fn package_for_target(target: &str, output_dir: &Path, debug_symbols: bool) -> Result<()> {
    std::fs::create_dir_all(output_dir)?;

    let target_dir = output_dir.join(target);
    std::fs::create_dir_all(&target_dir)?;

    match target {
        "windows" => package_windows(&target_dir, debug_symbols)?,
        "linux" => package_linux(&target_dir, debug_symbols)?,
        "web" => package_web(&target_dir)?,
        _ => anyhow::bail!("Unknown target: {}", target),
    }

    Ok(())
}

fn package_windows(output_dir: &Path, debug_symbols: bool) -> Result<()> {
    let release_dir = Path::new("target/x86_64-pc-windows-msvc/release");
    
    // Find the executable
    for entry in std::fs::read_dir(release_dir)? {
        let entry = entry?;
        let path = entry.path();
        
        if path.extension().map(|e| e == "exe").unwrap_or(false) {
            std::fs::copy(&path, output_dir.join(path.file_name().unwrap()))?;
        }
        
        // Copy debug symbols if requested
        if debug_symbols && path.extension().map(|e| e == "pdb").unwrap_or(false) {
            std::fs::copy(&path, output_dir.join(path.file_name().unwrap()))?;
        }
    }

    // Copy assets
    if Path::new("assets").exists() {
        copy_dir_recursive(Path::new("assets"), &output_dir.join("assets"))?;
    }

    Ok(())
}

fn package_linux(output_dir: &Path, debug_symbols: bool) -> Result<()> {
    let release_dir = Path::new("target/x86_64-unknown-linux-gnu/release");
    
    // Find the executable
    for entry in std::fs::read_dir(release_dir)? {
        let entry = entry?;
        let path = entry.path();
        let metadata = entry.metadata()?;
        
        // Check if it's an executable (not a library)
        if metadata.is_file() && !path.extension().is_some() {
            std::fs::copy(&path, output_dir.join(path.file_name().unwrap()))?;
            
            // Make executable on Linux
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let dest = output_dir.join(path.file_name().unwrap());
                let mut perms = std::fs::metadata(&dest)?.permissions();
                perms.set_mode(0o755);
                std::fs::set_permissions(&dest, perms)?;
            }
        }
    }

    // Copy assets
    if Path::new("assets").exists() {
        copy_dir_recursive(Path::new("assets"), &output_dir.join("assets"))?;
    }

    Ok(())
}

fn package_web(output_dir: &Path) -> Result<()> {
    // Copy wasm-bindgen output
    let pkg_dir = Path::new("target/wasm-pkg");
    if pkg_dir.exists() {
        copy_dir_recursive(pkg_dir, output_dir)?;
    }

    // Generate index.html if not exists
    let index_path = output_dir.join("index.html");
    if !index_path.exists() {
        std::fs::write(&index_path, generate_web_index_html())?;
    }

    // Copy assets
    if Path::new("assets").exists() {
        copy_dir_recursive(Path::new("assets"), &output_dir.join("assets"))?;
    }

    Ok(())
}

fn post_process_wasm(release: bool) -> Result<()> {
    println!("  {} Running wasm-bindgen...", style("→").dim());

    let profile = if release { "release" } else { "debug" };
    let wasm_dir = Path::new("target/wasm32-unknown-unknown").join(profile);
    
    // Find .wasm file
    let wasm_file = std::fs::read_dir(&wasm_dir)?
        .filter_map(|e| e.ok())
        .find(|e| e.path().extension().map(|ext| ext == "wasm").unwrap_or(false))
        .map(|e| e.path());

    if let Some(wasm_path) = wasm_file {
        let output_dir = Path::new("target/wasm-pkg");
        std::fs::create_dir_all(output_dir)?;

        let status = Command::new("wasm-bindgen")
            .arg(&wasm_path)
            .arg("--out-dir").arg(output_dir)
            .arg("--target").arg("web")
            .arg("--no-typescript")
            .status()?;

        if !status.success() {
            println!("  {} wasm-bindgen not found. Install with:", style("!").yellow());
            println!("      cargo install wasm-bindgen-cli");
        }
    }

    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());
        
        if src_path.is_dir() {
            copy_dir_recursive(&src_path, &dst_path)?;
        } else {
            std::fs::copy(&src_path, &dst_path)?;
        }
    }
    
    Ok(())
}

fn generate_web_index_html() -> &'static str {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>JE Game</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body { 
            background: #1a1a2e; 
            display: flex; 
            justify-content: center; 
            align-items: center; 
            min-height: 100vh;
        }
        canvas { 
            max-width: 100%; 
            max-height: 100vh;
        }
        #loading {
            position: absolute;
            color: #eee;
            font-family: system-ui, sans-serif;
        }
    </style>
</head>
<body>
    <div id="loading">Loading...</div>
    <canvas id="canvas"></canvas>
    <script type="module">
        import init from './je_game.js';
        
        async function run() {
            await init();
            document.getElementById('loading').style.display = 'none';
        }
        
        run();
    </script>
</body>
</html>
"#
}


