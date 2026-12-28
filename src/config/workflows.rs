use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use crate::{
    control::{ControlValidation, Workflow},
    private_fs::{create_private, create_private_dir, open_private_upgrading, reject_link},
};

super::local_id!(WorkflowName);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NamedWorkflow {
    pub name: WorkflowName,
    pub workflow: Workflow,
}

pub struct WorkflowStore {
    dir: PathBuf,
}

impl WorkflowStore {
    pub const MAX_BYTES: usize = 64 * 1024;

    pub fn new(config_dir: impl AsRef<Path>) -> io::Result<Self> {
        let root = config_dir.as_ref();
        if !root.is_absolute()
            || root
                .components()
                .any(|c| c == std::path::Component::ParentDir)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Expected absolute config directory",
            ));
        }
        Ok(Self {
            dir: root.join("workflows"),
        })
    }

    fn path(&self, name: &WorkflowName) -> PathBuf {
        self.dir.join(name.as_str()).with_extension("json")
    }

    fn prepare_dir(&self) -> io::Result<()> {
        if let Some(root) = self.dir.parent() {
            reject_link(root)?;
        }
        create_private_dir(&self.dir)?;
        Ok(())
    }

    fn validate(name: &WorkflowName, workflow: &Workflow) -> io::Result<()> {
        ControlValidation::workflow(workflow)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e.to_string()))?;
        if name.as_str().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid workflow name",
            ));
        }
        Ok(())
    }

    pub fn save(&self, name: WorkflowName, workflow: Workflow) -> io::Result<NamedWorkflow> {
        Self::validate(&name, &workflow)?;
        self.prepare_dir()?;
        let entry = NamedWorkflow { name, workflow };
        let bytes = serde_json::to_vec_pretty(&entry)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        if bytes.len() > Self::MAX_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Workflow too large",
            ));
        }
        let path = self.path(&entry.name);
        let tmp = super::credentials::sibling(&path, &format!("{}.json.tmp", uuid::Uuid::new_v4()));
        let mut file = create_private(&tmp)?;
        let result = file.write_all(&bytes).and_then(|()| file.sync_all());
        drop(file);
        result.inspect_err(|_| {
            let _ = fs::remove_file(&tmp);
        })?;
        reject_link(&path)?;
        #[cfg(windows)]
        {
            if path.exists() {
                fs::remove_file(&path)?;
            }
        }
        fs::rename(tmp, &path)?;
        Ok(entry)
    }

    pub fn load(&self, name: &WorkflowName) -> io::Result<NamedWorkflow> {
        self.prepare_dir()?;
        let path = self.path(name);
        let file = open_private_upgrading(&path)?;
        let meta = file.metadata()?;
        if meta.len() as usize > Self::MAX_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Workflow too large",
            ));
        }
        let mut text = String::new();
        file.take((Self::MAX_BYTES + 1) as u64)
            .read_to_string(&mut text)?;
        let entry: NamedWorkflow = serde_json::from_str(&text)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        if &entry.name != name {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Workflow name mismatch",
            ));
        }
        Self::validate(&entry.name, &entry.workflow)?;
        Ok(entry)
    }

    pub fn delete(&self, name: &WorkflowName) -> io::Result<()> {
        self.prepare_dir()?;
        let path = self.path(name);
        reject_link(&path)?;
        match fs::remove_file(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }

    pub fn list(&self) -> io::Result<Vec<String>> {
        self.prepare_dir()?;
        let mut names = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if let Ok(name) = stem.parse::<WorkflowName>() {
                names.push(name.as_str().to_owned());
            }
        }
        names.sort();
        names.dedup();
        Ok(names)
    }
}
