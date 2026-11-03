//! In-memory fake mods for `core` tests. No files, no game formats.

use std::collections::HashMap;
use std::path::PathBuf;

use crate::{Dependency, GameId, Mod, ModId};

pub fn test_mod(id: &str) -> Mod {
    Mod {
        id: ModId::new(GameId::new("testgame"), id),
        name: format!("Test Mod {id}"),
        version: None,
        description: None,
        summary: None,
        url: None,
        preview: None,
        authors: Vec::new(),
        path: PathBuf::from("test").join(id),
        source: "test".into(),
        supported_versions: Vec::new(),
        requires: Vec::new(),
        alternatives: HashMap::new(),
        load_after: Vec::new(),
        load_before: Vec::new(),
        incompatible_with: Vec::new(),
        extra: serde_json::Value::Null,
    }
}

pub fn ids(order: &[ModId]) -> Vec<&str> {
    order.iter().map(|id| id.id.as_str()).collect()
}

/// Builder-style helpers to describe relations in one line.
pub trait ModBuilder {
    fn requires(self, id: &str) -> Self;
    fn dependency(self, dependency: Dependency) -> Self;
    fn version(self, version: &str) -> Self;
    /// `alternative` also satisfies the requirement `id`.
    fn alternative(self, id: &str, alternative: &str) -> Self;
    fn load_after(self, id: &str) -> Self;
    fn load_before(self, id: &str) -> Self;
    fn incompatible_with(self, id: &str) -> Self;
    fn supports(self, version: &str) -> Self;
    fn at(self, path: &str) -> Self;
}

impl ModBuilder for Mod {
    fn requires(mut self, id: &str) -> Self {
        self.requires.push(Dependency::required(id));
        self
    }

    fn dependency(mut self, dependency: Dependency) -> Self {
        self.requires.push(dependency);
        self
    }

    fn version(mut self, version: &str) -> Self {
        self.version = Some(version.into());
        self
    }

    fn alternative(mut self, id: &str, alternative: &str) -> Self {
        self.alternatives
            .entry(id.into())
            .or_default()
            .push(alternative.into());
        self
    }

    fn load_after(mut self, id: &str) -> Self {
        self.load_after.push(id.into());
        self
    }

    fn load_before(mut self, id: &str) -> Self {
        self.load_before.push(id.into());
        self
    }

    fn incompatible_with(mut self, id: &str) -> Self {
        self.incompatible_with.push(id.into());
        self
    }

    fn supports(mut self, version: &str) -> Self {
        self.supported_versions.push(version.into());
        self
    }

    fn at(mut self, path: &str) -> Self {
        self.path = PathBuf::from(path);
        self
    }
}
