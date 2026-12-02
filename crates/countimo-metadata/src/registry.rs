use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

use countimo_types::DoctypeSlug;
use serde::de::DeserializeOwned;

use crate::error::MetadataError;
use crate::glossary::{GlossaryFile, GlossaryTerm};
use crate::spec::{
    DoctypeIndex, DoctypeSpec, SidebarSpec, SidebarsFile, WorkspaceSpec, WorkspacesFile,
};

#[derive(Debug, Clone)]
pub struct MetadataRegistry {
    doctypes: BTreeMap<String, DoctypeSpec>,
    by_name: BTreeMap<String, String>,
    glossary: BTreeMap<String, GlossaryTerm>,
    glossary_file: GlossaryFile,
    sidebars: Vec<SidebarSpec>,
    workspaces: Vec<WorkspaceSpec>,
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum SidebarsPayload {
    Wrapped(SidebarsFile),
    List(Vec<SidebarSpec>),
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum WorkspacesPayload {
    Wrapped(WorkspacesFile),
    List(Vec<WorkspaceSpec>),
}

fn load_json<T: DeserializeOwned>(path: &Path) -> Result<T, MetadataError> {
    let raw = fs::read_to_string(path).map_err(|source| MetadataError::Io {
        path: path.display().to_string(),
        source,
    })?;
    serde_json::from_str(&raw).map_err(|source| MetadataError::Json {
        path: path.display().to_string(),
        source,
    })
}

impl MetadataRegistry {
    pub fn load_from_dir(specs_dir: &Path) -> Result<Self, MetadataError> {
        let glossary_path = specs_dir.join("i18n/glossary_id.json");
        let glossary_file: GlossaryFile = load_json(&glossary_path)?;
        let mut glossary = BTreeMap::new();
        for term in &glossary_file.terms {
            if glossary
                .insert(term.glossary_key.clone(), term.clone())
                .is_some()
            {
                return Err(MetadataError::InvalidSpec(format!(
                    "duplikasi glossary_key: {}",
                    term.glossary_key
                )));
            }
        }

        let index_path = specs_dir.join("doctypes/index.json");
        let index: DoctypeIndex = load_json(&index_path)?;
        if index.count != index.doctypes.len() {
            return Err(MetadataError::InvalidSpec(format!(
                "index.count ({}) tidak cocok dengan jumlah entri ({})",
                index.count,
                index.doctypes.len()
            )));
        }

        let mut doctypes = BTreeMap::new();
        let mut by_name = BTreeMap::new();

        for entry in &index.doctypes {
            let slug = DoctypeSlug::parse(&entry.slug)
                .map_err(|err| MetadataError::InvalidSpec(err.to_string()))?;
            let spec_path = specs_dir.join(format!("doctypes/{}.json", slug.as_str()));
            let spec: DoctypeSpec = load_json(&spec_path)?;

            if spec.slug != entry.slug || spec.name != entry.name {
                return Err(MetadataError::InvalidSpec(format!(
                    "ketidakcocokan slug/name pada {}",
                    spec_path.display()
                )));
            }

            if let Some(ref gkey) = spec.glossary_key
                && !glossary.contains_key(gkey)
            {
                return Err(MetadataError::InvalidSpec(format!(
                    "glossary_key tidak dikenal pada {}: {gkey}",
                    spec.slug
                )));
            }

            let mut seen_fields = HashSet::with_capacity(spec.fields.len());
            for field in &spec.fields {
                if !seen_fields.insert(field.fieldname.as_str()) {
                    return Err(MetadataError::InvalidSpec(format!(
                        "duplikasi fieldname {} pada {}",
                        field.fieldname, spec.slug
                    )));
                }
                if let Some(ref gkey) = field.glossary_key
                    && !glossary.contains_key(gkey)
                {
                    return Err(MetadataError::InvalidSpec(format!(
                        "glossary_key tidak dikenal pada {}.{}: {gkey}",
                        spec.slug, field.fieldname
                    )));
                }
            }

            by_name.insert(spec.name.clone(), spec.slug.clone());
            doctypes.insert(spec.slug.clone(), spec);
        }

        let sidebars_path = specs_dir.join("navigation/sidebars.json");
        let sidebars = if sidebars_path.exists() {
            match load_json::<SidebarsPayload>(&sidebars_path)? {
                SidebarsPayload::Wrapped(file) => file.sidebars,
                SidebarsPayload::List(list) => list,
            }
        } else {
            Vec::new()
        };

        let workspaces_path = specs_dir.join("navigation/workspaces.json");
        let workspaces = if workspaces_path.exists() {
            match load_json::<WorkspacesPayload>(&workspaces_path)? {
                WorkspacesPayload::Wrapped(file) => file.workspaces,
                WorkspacesPayload::List(list) => list,
            }
        } else {
            Vec::new()
        };

        Ok(Self {
            doctypes,
            by_name,
            glossary,
            glossary_file,
            sidebars,
            workspaces,
        })
    }

    pub fn doctypes(&self) -> impl Iterator<Item = &DoctypeSpec> {
        self.doctypes.values()
    }

    pub fn len(&self) -> usize {
        self.doctypes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.doctypes.is_empty()
    }

    pub fn get(&self, slug: &str) -> Option<&DoctypeSpec> {
        self.doctypes.get(slug)
    }

    pub fn get_by_name(&self, name: &str) -> Option<&DoctypeSpec> {
        self.by_name
            .get(name)
            .and_then(|slug| self.doctypes.get(slug))
    }

    pub fn glossary_file(&self) -> &GlossaryFile {
        &self.glossary_file
    }

    pub fn get_term(&self, key: &str) -> Option<&GlossaryTerm> {
        self.glossary.get(key)
    }

    pub fn sidebars(&self) -> &[SidebarSpec] {
        &self.sidebars
    }

    pub fn workspaces(&self) -> &[WorkspaceSpec] {
        &self.workspaces
    }
}
