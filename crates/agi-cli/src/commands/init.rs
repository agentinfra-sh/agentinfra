use dialoguer::{Input, Select};
use std::fs;

pub async fn run(
    pkg_type: Option<String>,
    pkg_name: Option<String>,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    println!("Initializing a new Agent Infra package...\n");

    // Determine package type
    let type_str = if let Some(t) = pkg_type {
        t
    } else {
        let types = vec!["skill", "hook", "mcp", "agent", "bundle"];
        let selection = Select::new()
            .with_prompt("Package type")
            .items(&types)
            .default(0)
            .interact()?;
        types[selection].to_string()
    };

    // Determine package name
    let name = if let Some(n) = pkg_name {
        n
    } else {
        Input::<String>::new()
            .with_prompt("Package name (@scope/name)")
            .interact_text()?
    };

    // Get description
    let description: String = Input::new()
        .with_prompt("Description")
        .default(format!("A {} package", type_str))
        .interact_text()?;

    // Get author
    let author: String = Input::new()
        .with_prompt("Author name")
        .default("author".to_string())
        .interact_text()?;

    // Generate agi.toml
    let entry = match type_str.as_str() {
        "skill" => "SKILL.md",
        "hook" => "hook.sh",
        "mcp" => "setup.sh",
        "agent" => "agent.md",
        "bundle" => "",
        _ => "SKILL.md",
    };

    let mut toml_content = format!(
        r#"spec = "1"

[package]
name = "{name}"
version = "0.1.0"
type = "{type_str}"
description = "{description}"
"#
    );

    if !entry.is_empty() {
        toml_content.push_str(&format!("entry = \"{entry}\"\n"));
    }

    toml_content.push_str(&format!(
        r#"license = "MIT"
keywords = []
platforms = ["claude-code"]

[author]
name = "{author}"
"#
    ));

    // Write agi.toml
    fs::write("agi.toml", &toml_content)?;
    println!("  Created agi.toml");

    // Create entry file with boilerplate
    match type_str.as_str() {
        "skill" => {
            let skill_content = format!(
                "# {}\n\n{}\n\n## Instructions\n\n- TODO: Add your skill instructions here\n",
                name, description
            );
            fs::write("SKILL.md", skill_content)?;
            println!("  Created SKILL.md");
        }
        "hook" => {
            let hook_content = "#!/bin/bash\n# Hook script\n# Arguments: $1 = event type, $2 = file path\n\necho \"Hook triggered: $1 $2\"\n";
            fs::write("hook.sh", hook_content)?;
            println!("  Created hook.sh");
        }
        "mcp" => {
            let setup_content =
                "#!/bin/bash\n# MCP server setup script\necho \"Setting up MCP server...\"\n";
            fs::write("setup.sh", setup_content)?;
            println!("  Created setup.sh");
        }
        "agent" => {
            let agent_content = format!(
                "# {}\n\n{}\n\n## Personality\n\n- TODO: Define agent personality\n\n## Skills\n\n- TODO: List agent skills\n",
                name, description
            );
            fs::write("agent.md", agent_content)?;
            println!("  Created agent.md");
        }
        "bundle" => {
            // Bundles don't have entry files
        }
        _ => {}
    }

    println!("\n\u{2713} Package initialized. Edit agi.toml to configure your package.");
    Ok(())
}
