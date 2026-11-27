use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{Folder, Request};

use super::error::{Result, StorageError};
use super::file_name::{ENVIRONMENTS_DIR, FOLDER_FILE, PROJECT_FILE};
use super::toml_file;

/// A request file found in the project.
#[derive(Debug)]
pub struct RequestNode {
    pub path: PathBuf,
    pub request: Request,
}

/// A folder of requests, with its metadata and contents.
#[derive(Debug)]
pub struct FolderNode {
    pub dir: PathBuf,
    pub meta: Folder,
    pub children: Vec<Node>,
}

#[derive(Debug)]
pub enum Node {
    Folder(FolderNode),
    Request(RequestNode),
}

/// The project contents. Broken files are skipped and reported in `warnings`.
#[derive(Debug)]
pub struct Tree {
    pub nodes: Vec<Node>,
    pub warnings: Vec<String>,
}

/// Loads the whole project tree: folders first, then requests, each sorted by name.
pub fn load(root: &Path) -> Result<Tree> {
    let mut warnings = Vec::new();
    let nodes = load_dir(root, true, &mut warnings)?;
    Ok(Tree { nodes, warnings })
}

fn load_dir(dir: &Path, is_root: bool, warnings: &mut Vec<String>) -> Result<Vec<Node>> {
    let mut folders = Vec::new();
    let mut requests = Vec::new();
    for path in sorted_entries(dir)? {
        let name = entry_name(&path);
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            if !(is_root && name == ENVIRONMENTS_DIR) {
                folders.push(load_folder(&path, warnings)?);
            }
        } else if is_request_file(&path, &name) {
            requests.extend(load_request(&path, warnings));
        }
    }
    folders.append(&mut requests);
    Ok(folders)
}

fn load_folder(dir: &Path, warnings: &mut Vec<String>) -> Result<Node> {
    let meta = load_folder_meta(dir, warnings);
    let children = load_dir(dir, false, warnings)?;
    Ok(Node::Folder(FolderNode {
        dir: dir.to_path_buf(),
        meta,
        children,
    }))
}

fn load_folder_meta(dir: &Path, warnings: &mut Vec<String>) -> Folder {
    let fallback = Folder {
        name: entry_name(dir),
        description: String::new(),
    };
    let path = dir.join(FOLDER_FILE);
    if !path.exists() {
        return fallback;
    }
    toml_file::read(&path).unwrap_or_else(|error: StorageError| {
        warnings.push(error.to_string());
        fallback
    })
}

fn load_request(path: &Path, warnings: &mut Vec<String>) -> Option<Node> {
    match toml_file::read::<Request>(path) {
        Ok(request) => Some(Node::Request(RequestNode {
            path: path.to_path_buf(),
            request,
        })),
        Err(error) => {
            warnings.push(error.to_string());
            None
        }
    }
}

fn sorted_entries(dir: &Path) -> Result<Vec<PathBuf>> {
    let entries = fs::read_dir(dir).map_err(StorageError::io(dir))?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(std::result::Result::ok)
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    Ok(paths)
}

fn is_request_file(path: &Path, name: &str) -> bool {
    path.extension().is_some_and(|ext| ext == "toml") && name != PROJECT_FILE && name != FOLDER_FILE
}

fn entry_name(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::test_support::{PING, write_file};

    fn sample_root() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        write_file(dir.path(), "b.toml", PING);
        write_file(dir.path(), "users/folder.toml", "name = \"Users\"\n");
        write_file(dir.path(), "users/get.toml", PING);
        dir
    }

    #[test]
    fn loads_folders_before_requests() {
        let dir = sample_root();
        let tree = load(dir.path()).unwrap();
        let Node::Folder(folder) = &tree.nodes[0] else {
            panic!("folder first")
        };
        assert_eq!(folder.meta.name, "Users");
        assert_eq!(folder.children.len(), 1);
        assert!(matches!(tree.nodes[1], Node::Request(_)));
    }

    #[test]
    fn skips_hidden_environments_and_owned_files() {
        let dir = sample_root();
        write_file(dir.path(), ".git/x.toml", PING);
        write_file(dir.path(), "environments/dev.toml", "[variables]\n");
        write_file(dir.path(), "project.toml", "name = \"API\"\n");
        write_file(dir.path(), "notes.md", "text");
        assert_eq!(load(dir.path()).unwrap().nodes.len(), 2);
    }

    #[test]
    fn broken_request_becomes_a_warning() {
        let dir = sample_root();
        write_file(dir.path(), "broken.toml", "name = ");
        let tree = load(dir.path()).unwrap();
        assert_eq!(tree.nodes.len(), 2);
        assert!(tree.warnings[0].contains("broken.toml"));
    }

    #[test]
    fn folder_without_meta_uses_directory_name() {
        let dir = tempfile::tempdir().unwrap();
        write_file(dir.path(), "auth/login.toml", PING);
        let tree = load(dir.path()).unwrap();
        let Node::Folder(folder) = &tree.nodes[0] else {
            panic!("folder expected")
        };
        assert_eq!(folder.meta.name, "auth");
    }

    #[test]
    fn broken_folder_meta_falls_back_with_warning() {
        let dir = tempfile::tempdir().unwrap();
        write_file(dir.path(), "auth/folder.toml", "name = ");
        let tree = load(dir.path()).unwrap();
        assert_eq!(tree.warnings.len(), 1);
    }
}
