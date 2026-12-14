use super::Productivity;
use std::collections::BTreeSet;

// A slash is part of existing labels such as XML / XSD / WSDL.
pub(crate) const SEPARATOR: &str = " › ";

pub(super) fn starter_folders() -> Vec<String> {
    let mut folders = Vec::new();
    for (parent, children) in [
        (
            "Functional",
            "Customer|Account|AA (Arrangement Architecture)|Deposits|Lending|Payment|Accounting|Write-Off",
        ),
        (
            "Coding",
            "L3|TAFJ Componentization|OFS|REST API|XML / XSD / WSDL|Integration",
        ),
        (
            "Coding › L3",
            "Routines|Enquiries|Versions|Local Applications|Validation|Input & Authorization|Batch & Services|Common Functions",
        ),
        (
            "Coding › TAFJ Componentization",
            "Java Hooks|Record Lifecycle|Enquiry Hooks|Service Lifecycle|Component APIs|JAR Packaging|Configuration|Troubleshooting",
        ),
        (
            "Correction Steps",
            "Data Correction|Transaction Reversal|Balance Correction|Reconciliation|COB Issues|Rollback Procedures",
        ),
        (
            "Query Scripts",
            "Oracle SQL|Investigation|Data Validation|Reconciliation|Reporting|Performance Tuning",
        ),
    ] {
        if !parent.contains(SEPARATOR) {
            folders.push(parent.to_owned());
        }
        folders.extend(
            children
                .split('|')
                .map(|child| format!("{parent}{SEPARATOR}{child}")),
        );
    }
    folders.extend(
        [
            "Error & Solution",
            "COB & Batch",
            "Deployment Guides",
            "Technical Architecture",
            "Business Rules",
            "SOP & Documentation",
            "Personal Notes",
        ]
        .map(String::from),
    );
    folders
}

pub(crate) fn in_folder(path: &str, folder: &str) -> bool {
    folder.is_empty()
        || path == folder
        || path
            .strip_prefix(folder)
            .is_some_and(|suffix| suffix.starts_with(SEPARATOR))
}
impl Productivity {
    // Include free-text categories from earlier releases, even if users never edit them.
    pub fn folder_list(&self) -> BTreeSet<&str> {
        self.folders
            .iter()
            .chain(self.notes.iter().map(|note| &note.category))
            .map(String::as_str)
            .filter(|path| !path.is_empty())
            .collect()
    }
    pub fn retain_category(&mut self, index: usize) {
        let category = &self.notes[index].category;
        if !category.is_empty() && !self.folders.contains(category) {
            self.folders.push(category.clone());
        }
    }

    pub fn save_folder(
        &mut self,
        original: &str,
        parent: &str,
        name: &str,
    ) -> Result<String, &'static str> {
        let name = name.trim();
        if name.is_empty() || name.contains('›') || name.chars().any(char::is_control) {
            return Err("Enter a folder name without ›.");
        }
        let folders = self.folder_list();
        if (!original.is_empty() && !folders.contains(original))
            || (!parent.is_empty() && !folders.contains(parent))
        {
            return Err("Folder unavailable.");
        }
        if !original.is_empty() && in_folder(parent, original) {
            return Err("Choose a parent outside this folder.");
        }
        let new = if parent.is_empty() {
            name.to_owned()
        } else {
            format!("{parent}{SEPARATOR}{name}")
        };
        let normalized = new.to_lowercase();
        if folders
            .iter()
            .any(|path| *path != original && path.to_lowercase() == normalized)
        {
            return Err("A folder with this name already exists here.");
        }
        if original.is_empty() {
            if !parent.is_empty() && !self.folders.iter().any(|path| path == parent) {
                self.folders.push(parent.to_owned());
            }
            self.folders.push(new.clone());
        } else {
            let mut updated: Vec<_> = folders.into_iter().map(str::to_owned).collect();
            for path in updated
                .iter_mut()
                .chain(self.notes.iter_mut().map(|n| &mut n.category))
            {
                if in_folder(path, original) {
                    path.replace_range(..original.len(), &new);
                }
            }
            self.folders = updated;
        }
        Ok(new)
    }
    pub fn remove_folder(&mut self, folder: &str) -> Result<(), &'static str> {
        if folder.is_empty()
            || self.notes.iter().any(|n| in_folder(&n.category, folder))
            || self
                .folders
                .iter()
                .any(|p| p != folder && in_folder(p, folder))
        {
            return Err("Move notes and subfolders before removing this folder.");
        }
        self.folders.retain(|p| p != folder);
        Ok(())
    }
}
