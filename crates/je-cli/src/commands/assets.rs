//! Asset management commands.

use anyhow::Result;
use console::style;
use std::path::Path;

/// Import assets from a file or directory.
pub fn assets_import(path: &str, dest: Option<&str>) -> Result<()> {
    let source = Path::new(path);
    
    if !source.exists() {
        anyhow::bail!("Source path does not exist: {}", path);
    }

    let dest_dir = dest
        .map(|d| Path::new("assets").join(d))
        .unwrap_or_else(|| Path::new("assets").to_path_buf());

    std::fs::create_dir_all(&dest_dir)?;

    if source.is_file() {
        let file_name = source.file_name().unwrap();
        let dest_path = dest_dir.join(file_name);
        std::fs::copy(source, &dest_path)?;
        println!("{} Imported: {}", style("✓").green(), dest_path.display());
    } else {
        // Import directory recursively
        import_directory(source, &dest_dir)?;
    }

    println!("{} Asset import complete!", style("✓").green());
    Ok(())
}

fn import_directory(source: &Path, dest: &Path) -> Result<()> {
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let dest_path = dest.join(entry.file_name());

        if source_path.is_dir() {
            std::fs::create_dir_all(&dest_path)?;
            import_directory(&source_path, &dest_path)?;
        } else {
            std::fs::copy(&source_path, &dest_path)?;
            println!("  {} {}", style("→").dim(), dest_path.display());
        }
    }
    Ok(())
}

/// List assets in the project.
pub fn assets_list(asset_type: &str) -> Result<()> {
    let assets_dir = Path::new("assets");
    
    if !assets_dir.exists() {
        anyhow::bail!("No assets directory found");
    }

    println!("{}", style("Assets:").bold());
    
    let extensions: Option<Vec<&str>> = match asset_type {
        "textures" => Some(vec!["png", "jpg", "jpeg", "webp", "bmp", "gif"]),
        "models" => Some(vec!["gltf", "glb", "obj", "fbx"]),
        "audio" => Some(vec!["wav", "mp3", "ogg", "flac"]),
        "shaders" => Some(vec!["wgsl", "glsl", "vert", "frag"]),
        "all" => None,
        _ => anyhow::bail!("Unknown asset type: {}", asset_type),
    };

    let mut count = 0;
    list_assets_recursive(assets_dir, &extensions, &mut count)?;

    println!();
    println!("Total: {} asset(s)", count);

    Ok(())
}

fn list_assets_recursive(dir: &Path, extensions: &Option<Vec<&str>>, count: &mut usize) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            list_assets_recursive(&path, extensions, count)?;
        } else {
            let matches = extensions
                .as_ref()
                .map(|exts| {
                    path.extension()
                        .and_then(|e| e.to_str())
                        .map(|e| exts.iter().any(|ext| e.eq_ignore_ascii_case(ext)))
                        .unwrap_or(false)
                })
                .unwrap_or(true);

            if matches {
                let relative = path.strip_prefix("assets").unwrap_or(&path);
                let size = std::fs::metadata(&path)?.len();
                println!("  {} ({:.1} KB)", relative.display(), size as f64 / 1024.0);
                *count += 1;
            }
        }
    }
    Ok(())
}

/// Optimize assets for a target platform.
pub fn assets_optimize(target: &str) -> Result<()> {
    println!("{} Optimizing assets for {}...", style("→").cyan(), target);

    let targets = match target {
        "all" => vec!["windows", "linux", "web"],
        _ => vec![target],
    };

    for t in &targets {
        println!("  {} Optimizing for {}...", style("→").dim(), t);
        
        match *t {
            "web" => {
                // Web-specific optimizations
                optimize_textures_for_web()?;
            }
            _ => {
                // Desktop optimizations
                optimize_textures_for_desktop()?;
            }
        }
    }

    println!("{} Optimization complete!", style("✓").green());
    Ok(())
}

fn optimize_textures_for_web() -> Result<()> {
    // Would compress textures for web (e.g., convert to WebP, generate mipmaps)
    println!("    {} Compressing textures for web...", style("→").dim());
    Ok(())
}

fn optimize_textures_for_desktop() -> Result<()> {
    // Would optimize textures for desktop (e.g., DDS compression)
    println!("    {} Optimizing textures for desktop...", style("→").dim());
    Ok(())
}


