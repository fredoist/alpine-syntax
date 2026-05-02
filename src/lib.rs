use zed_extension_api::{self as zed, LanguageServerId, Result};

const NPM_PACKAGE: &str = "alpine-ls";
const SERVER_BINARY: &str = "alpine-ls";

struct AlpineExtension {
    cached_binary: Option<String>,
}

impl zed::Extension for AlpineExtension {
    fn new() -> Self {
        AlpineExtension {
            cached_binary: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let extension_dir = std::env::current_dir().map_err(|err| err.to_string())?;
        let extension_dir = extension_dir
            .to_str()
            .ok_or_else(|| "extension directory path is not valid UTF-8".to_string())?;
        let extension_binary = format!("{}/node_modules/.bin/{}", extension_dir, SERVER_BINARY);

        // 1. Use cached path if available
        if let Some(path) = &self.cached_binary {
            if std::path::Path::new(path).exists() {
                return command_for_server(path.clone());
            }
        }

        // 2. Prefer a server already available in the user's environment.
        if let Some(server_path) = worktree.which(SERVER_BINARY) {
            self.cached_binary = Some(server_path.clone());
            return command_for_server(server_path);
        }

        // 3. Install or update the npm package managed by Zed for this extension.
        let installed = zed::npm_package_installed_version(NPM_PACKAGE)?;
        let latest = zed::npm_package_latest_version(NPM_PACKAGE)?;

        if installed.as_ref() != Some(&latest) {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );
            zed::npm_install_package(NPM_PACKAGE, &latest)?;
        }

        if std::path::Path::new(&extension_binary).exists() {
            self.cached_binary = Some(extension_binary.clone());
            return command_for_server(extension_binary);
        }

        Err(format!(
            "{} binary not found after installing {}@{}. Checked: {}",
            SERVER_BINARY, NPM_PACKAGE, latest, extension_binary
        ))
    }
}

fn command_for_server(server_path: String) -> Result<zed::Command> {
    if server_path.ends_with(".js") {
        Ok(zed::Command {
            command: zed::node_binary_path()?,
            args: vec![server_path, "--stdio".to_string()],
            env: vec![],
        })
    } else {
        Ok(zed::Command {
            command: server_path,
            args: vec!["--stdio".to_string()],
            env: vec![],
        })
    }
}

zed::register_extension!(AlpineExtension);
