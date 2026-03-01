use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct CapsuleMeta {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CapsuleManifest {
    pub capsules: Vec<CapsuleMeta>,
}

#[derive(Debug, Clone)]
pub struct CapsuleRegistry {
    metas: HashMap<String, CapsuleMeta>,
}

impl CapsuleRegistry {
    pub fn load_from_file(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let text = fs::read_to_string(path)?;
        let manifest: CapsuleManifest = serde_json::from_str(&text)?;
        let metas = manifest
            .capsules
            .into_iter()
            .map(|m| (m.name.clone(), m))
            .collect();
        Ok(Self { metas })
    }

    pub fn get(&self, name: &str) -> Option<&CapsuleMeta> {
        self.metas.get(name)
    }

    pub fn list(&self) -> Vec<&CapsuleMeta> {
        let mut v: Vec<&CapsuleMeta> = self.metas.values().collect();
        v.sort_by(|a, b| a.name.cmp(&b.name));
        v
    }
}
