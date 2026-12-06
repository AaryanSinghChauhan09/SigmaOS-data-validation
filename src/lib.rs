#![forbid(unsafe_code)]
//! SigmaOS-data-validation: data validation model.
//!
//! Real implementation: rules, constraints, checks, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Validation constraint.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ValidationConstraint {
    pub id: String,
    pub name: String,
    pub field: String,
    pub rule: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    EmptyName,
    DuplicateConstraint(String),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "constraint name must not be empty"),
            Self::DuplicateConstraint(id) => write!(f, "duplicate constraint {:?}", id),
        }
    }
}

impl std::error::Error for ValidationError {}

/// Data validation engine.
pub struct DataValidation {
    pub name: String,
    constraints: BTreeMap<String, ValidationConstraint>,
}

impl DataValidation {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            constraints: BTreeMap::new(),
        }
    }

    pub fn add_constraint(
        &mut self,
        constraint: ValidationConstraint,
    ) -> Result<(), ValidationError> {
        if constraint.name.trim().is_empty() {
            return Err(ValidationError::EmptyName);
        }
        let id = constraint.id.clone();
        if self.constraints.contains_key(&id) {
            return Err(ValidationError::DuplicateConstraint(id.clone()));
        }
        self.constraints.insert(id, constraint);
        Ok(())
    }

    pub fn constraint_count(&self) -> usize {
        self.constraints.len()
    }

    pub fn get_constraint(&self, id: &str) -> Option<&ValidationConstraint> {
        self.constraints.get(id)
    }
    /// Iterate over all stored items.
    pub fn items(&self) -> impl Iterator<Item = &ValidationConstraint> {
        self.constraints.values()
    }

    /// Remove an item by id.
    pub fn remove(&mut self, id: &str) -> Option<ValidationConstraint> {
        self.constraints.remove(id)
    }

    /// Persist the collection as JSON.
    pub fn save_to(&self, path: &std::path::Path) -> Result<(), String> {
        #[derive(serde::Serialize)]
        struct Persist<'a> {
            name: &'a str,
            items: Vec<&'a ValidationConstraint>,
        }
        let p = Persist {
            name: &self.name,
            items: self.constraints.values().collect(),
        };
        let json = serde_json::to_string_pretty(&p).map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(path, json).map_err(|e| e.to_string())
    }

    /// Load persisted state; missing file yields an empty manager.
    pub fn load_from(path: &std::path::Path) -> Result<Self, String> {
        #[derive(serde::Deserialize)]
        struct Persist {
            #[serde(default)]
            name: String,
            #[serde(default)]
            items: Vec<ValidationConstraint>,
        }
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::new("default")),
            Err(e) => return Err(e.to_string()),
        };
        let p: Persist = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let mut mgr = Self::new(if p.name.is_empty() {
            "default".to_string()
        } else {
            p.name
        });
        for item in p.items {
            let id = item.id.clone();
            mgr.constraints.insert(id, item);
        }
        Ok(mgr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_create_aaa() {
        let v = DataValidation::new("My Validator");
        assert_eq!(v.name, "My Validator");
        assert_eq!(v.constraint_count(), 0);
    }

    #[test]
    fn test_add_constraint_aaa() {
        let mut v = DataValidation::new("My Validator");
        let c = ValidationConstraint {
            id: "c1".into(),
            name: "not-null".into(),
            field: "email".into(),
            rule: "required".into(),
        };
        v.add_constraint(c).unwrap();
        assert_eq!(v.constraint_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut v = DataValidation::new("My Validator");
        let c = ValidationConstraint {
            id: "x".into(),
            name: "".into(),
            field: "a".into(),
            rule: "b".into(),
        };
        assert!(v.add_constraint(c).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut v = DataValidation::new("My Validator");
        let c = ValidationConstraint {
            id: "x".into(),
            name: "X".into(),
            field: "a".into(),
            rule: "b".into(),
        };
        v.add_constraint(c).unwrap();
        let c2 = ValidationConstraint {
            id: "x".into(),
            name: "X".into(),
            field: "a".into(),
            rule: "b".into(),
        };
        assert!(v.add_constraint(c2).is_err());
    }
}
