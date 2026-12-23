use crate::discord::{Activity, Kind};
use crate::net::get_json;
use crate::picker::Named;
use fancy_regex::Regex;
use serde::Deserialize;
use serde_json::{json, Map, Value};

// File type table and icons from the VSCord extension (MIT), pinned to one version.
const VSCORD: &str = "https://raw.githubusercontent.com/leonardssh/vscord/1807e6d0e0c63adf4019d9a4d654cd3742ab559b";

#[derive(Clone, Debug, PartialEq)]
pub struct CodeFile {
    pub name: String,
    pub file: String,
    pub folder: Option<String>,
}

impl Named for CodeFile {
    fn name(&self) -> &str {
        &self.name
    }
}

/// "my-project/src/app.js" is the file app.js in the folder src.
pub fn split_path(path: &str) -> Option<CodeFile> {
    let mut parts = path.split(['/', '\\']).filter(|part| !part.trim().is_empty()).rev();
    let file = parts.next()?.to_string();
    let folder = parts.next().map(String::from);
    let place = folder
        .as_ref()
        .map(|folder| format!(", in {folder}"))
        .unwrap_or_default();
    Some(CodeFile {
        name: format!("Working on {file}{place}"),
        file,
        folder,
    })
}

#[derive(Deserialize)]
struct Languages {
    #[serde(rename = "KNOWN_EXTENSIONS")]
    extensions: Map<String, Value>,
}

// The table maps patterns written as "/pattern/flags" to an icon name; the first match wins.
fn pick_icon(table: &Map<String, Value>, file: &str) -> String {
    let matches = |key: &str| {
        let Some((pattern, flags)) = key.strip_prefix('/').and_then(|rest| rest.rsplit_once('/')) else {
            return false;
        };
        // JavaScript reads \p as a plain p, Rust as the start of a character class.
        let pattern = pattern.replace(r"\p", "p");
        let prefix = if flags.contains('i') { "(?i)" } else { "" };
        Regex::new(&format!("{prefix}{pattern}")).is_ok_and(|regex| regex.is_match(file).unwrap_or(false))
    };
    let known = table
        .iter()
        .find(|(key, _)| matches(key))
        .and_then(|(_, icon)| icon["image"].as_str());
    // Types missing from the table, because the extension gets them from VS Code itself.
    let extra = || match file.rsplit('.').next().unwrap_or_default().to_lowercase().as_str() {
        "md" => "markdown",
        "html" | "htm" => "html",
        "cjs" => "js",
        "ipynb" => "python",
        "h" => "c",
        "ini" => "manifest",
        _ => "text",
    };
    known.unwrap_or_else(extra).to_string()
}

pub fn find_icon(file: &str) -> String {
    match get_json::<Languages>(&format!("{VSCORD}/src/data/languages.json"), &[], 5) {
        Ok(languages) => pick_icon(&languages.extensions, file),
        Err(_) => "text".into(), // a missing icon should not stop the status
    }
}

// "Watching" because a real game covers "Playing", and "VS Code" because a real extension's
// "Visual Studio Code" status would clash with the same name.
pub fn coding(code: &CodeFile, icon: &str) -> Activity {
    let image = |name: &str| format!("{VSCORD}/assets/icons/{name}.png");
    Activity {
        kind: Kind::Watching,
        fields: json!({
            "name": "VS Code",
            "details": format!("Working on {}", code.file),
            "state": code.folder.as_ref().map(|folder| format!("In {folder}")),
            "assets": {
                "large_image": image(icon),
                "small_image": image("vscode"),
                "small_text": "Visual Studio Code",
            },
        }),
        length: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_file_and_its_folder_with_either_slash() {
        let parts = |path| split_path(path).map(|code| (code.file, code.folder));
        assert_eq!(
            parts("my-project/src/app.js"),
            Some(("app.js".into(), Some("src".into())))
        );
        assert_eq!(
            parts("my-project\\app.js"),
            Some(("app.js".into(), Some("my-project".into())))
        );
        assert_eq!(parts("app.js"), Some(("app.js".into(), None)));
        assert_eq!(parts("/"), None);
    }

    #[test]
    fn uses_the_first_matching_icon_or_text() {
        let table = json!({
            r"/^package\.json$/i": { "image": "npm" },
            r"/\.json$/i": { "image": "json" },
            r"/^\.\prettierrc$/": { "image": "prettier" },
        });
        let icon = |file| pick_icon(table.as_object().unwrap(), file);
        assert_eq!(icon("Package.json"), "npm");
        assert_eq!(icon("data.json"), "json");
        assert_eq!(icon(".prettierrc"), "prettier");
        assert_eq!(icon("README.md"), "markdown");
        assert_eq!(icon("notes"), "text");
    }

    #[test]
    fn avoids_the_real_extension_name() {
        assert_eq!(
            coding(&split_path("web/app.js").unwrap(), "js").fields["name"],
            "VS Code"
        );
    }
}
