use clap::{Parser, Subcommand};
use std::fs;
use std::path::Path;

#[derive(Parser)]
#[command(name = "helper")]
#[command(about = "A CLI tool for managing Bevy entity modules")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new entity module
    Entity {
        /// Name of the entity (snake_case)
        name: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Entity { name } => {
            if let Err(e) = create_entity(&name) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    }
}

fn create_entity(name: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Validate snake_case
    if !is_snake_case(name) {
        return Err(format!("Entity name '{}' must be in snake_case", name).into());
    }

    let pascal_name = snake_to_pascal(name);
    let current_dir = std::env::current_dir()?;

    // Create the entity directory
    let entity_dir = current_dir.join(name);
    fs::create_dir_all(&entity_dir)?;

    // Create mod.rs
    let mod_content = format!(
        r#"use bevy::prelude::*;

use systems::*;

use components::*;

pub mod components;

mod systems;

pub struct {}Plugin;

impl Plugin for {}Plugin {{
    fn build(&self, app: &mut App) {{
    }}
}}
"#,
        pascal_name, pascal_name
    );
    fs::write(entity_dir.join("mod.rs"), mod_content)?;

    // Create components.rs
    let components_content = format!(
        r#"// Components related to {}

use super::*;
"#,
        pascal_name
    );
    fs::write(entity_dir.join("components.rs"), components_content)?;

    // Create systems.rs
    let systems_content = format!(
        r#"// Systems for {}

use super::*;
"#,
        pascal_name
    );
    fs::write(entity_dir.join("systems.rs"), systems_content)?;

    // Check if parent directory has mod.rs and add mod declaration
    let parent_mod = current_dir.join("mod.rs");
    if parent_mod.exists() {
        add_mod_declaration(&parent_mod, name)?;
    }

    println!("Created entity module '{}' successfully!", name);
    Ok(())
}

fn add_mod_declaration(
    mod_path: &Path,
    module_name: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let content = fs::read_to_string(mod_path)?;

    // Check if mod declaration already exists
    let mod_decl = format!("mod {module_name};\nuse {module_name}::*;");
    if content.contains(&mod_decl) {
        return Ok(()); // Already exists, skip
    }

    // Add mod declaration at the top
    let new_content = format!("{}\n{}", mod_decl, content);
    fs::write(mod_path, new_content)?;

    Ok(())
}

fn snake_to_pascal(s: &str) -> String {
    s.split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str(),
            }
        })
        .collect()
}

fn is_snake_case(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_lowercase() || c.is_ascii_digit() || c == '_')
        && !s.starts_with('_')
        && !s.ends_with('_')
        && !s.contains("__")
}
