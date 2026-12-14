use crate::domain::model::Flag;
use crate::{domain::model::Ticket, domain::views::Preset};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn default_modules() -> Vec<String> {
    [
        "Customer", "AA", "Payment", "WriteOff", "Account", "Deposits",
    ]
    .map(String::from)
    .into()
}

pub const MAX_MODULES: usize = 256;
pub const MAX_MODULE_CHARS: usize = 128;

fn read_modules<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> std::result::Result<Vec<String>, D::Error> {
    use serde::de::{Error, SeqAccess, Visitor};
    struct Modules;
    impl<'de> Visitor<'de> for Modules {
        type Value = Vec<String>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an array of module names")
        }
        fn visit_seq<A: SeqAccess<'de>>(
            self,
            mut seq: A,
        ) -> std::result::Result<Self::Value, A::Error> {
            let mut names = Vec::new();
            while let Some(name) = seq.next_element::<String>()? {
                if names.len() >= MAX_MODULES {
                    return Err(A::Error::custom("Maximum 256 modules."));
                }
                if name.chars().nth(MAX_MODULE_CHARS).is_some() {
                    return Err(A::Error::custom(
                        "Module names cannot exceed 128 characters.",
                    ));
                }
                names.push(name);
            }
            Ok(names)
        }
    }
    input.deserialize_seq(Modules)
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
pub struct TicketDraft {
    #[serde(default)]
    pub work: crate::domain::model::Work,
    pub ticket: Ticket,
    pub note: String,
    pub quick: bool,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Document {
    #[serde(default)]
    pub productivity: super::productivity::Productivity,
    pub(crate) schema_version: u32,
    pub next_ticket_key: u64,
    pub tickets: Vec<Ticket>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub overdue_history: std::collections::BTreeMap<chrono::NaiveDate, usize>,
    pub presets: Vec<Preset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recycled: Vec<Ticket>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft: Option<Box<TicketDraft>>,
    #[serde(default = "default_modules", deserialize_with = "read_modules")]
    pub modules: Vec<String>,
}

impl Default for Document {
    fn default() -> Self {
        Self {
            schema_version: 1,
            productivity: Default::default(),
            next_ticket_key: 1,
            tickets: Vec::new(),
            overdue_history: Default::default(),
            presets: Vec::new(),
            recycled: Vec::new(),
            draft: None,
            modules: default_modules(),
        }
    }
}
#[cfg(any(windows, test))]
#[derive(Default)]
pub struct ModuleEdit {
    pub original: Option<String>,
    pub in_use: bool,
    pub name: String,
}

#[cfg(any(windows, test))]
impl Document {
    pub fn matches_original(
        &self,
        ticket: &Ticket,
        initial_start: Option<chrono::NaiveDate>,
    ) -> bool {
        match self.tickets.iter().find(|t| t.key == ticket.key) {
            Some(saved) => saved == ticket,
            None => {
                initial_start.is_some_and(|date| *ticket == Ticket::new(self.next_ticket_key, date))
            }
        }
    }

    pub fn observe_overdue(&mut self, today: chrono::NaiveDate) {
        let count = self
            .tickets
            .iter()
            .filter(|t| t.progress < 100 && t.due.is_some_and(|d| d < today))
            .count();
        self.overdue_history.insert(today, count);
        while self.overdue_history.len() > 90 {
            self.overdue_history.pop_first();
        }
    }
}
impl Document {
    pub fn move_ticket(&mut self, key: u64, restore: bool) -> Result<()> {
        if !restore
            && self
                .productivity
                .timer
                .as_ref()
                .is_some_and(|t| t.key == key)
        {
            return Err("Stop the current timer first.".into());
        }
        let (from, to) = if restore {
            (&mut self.recycled, &mut self.tickets)
        } else {
            (&mut self.tickets, &mut self.recycled)
        };
        let index = from
            .iter()
            .position(|t| t.key == key)
            .ok_or("Ticket unavailable.")?;
        if restore {
            from[index].validate(to)?;
        }
        to.push(from.remove(index));
        Ok(())
    }
}
#[cfg(any(windows, test))]
impl Document {
    pub fn module_edits(&self) -> Vec<ModuleEdit> {
        let used = self.used_modules();
        self.modules
            .iter()
            .map(|name| ModuleEdit {
                original: Some(name.clone()),
                in_use: used.contains(name.as_str()),
                name: name.clone(),
            })
            .collect()
    }

    fn used_modules(&self) -> HashSet<&str> {
        self.tickets
            .iter()
            .chain(&self.recycled)
            .map(|ticket| ticket.module.as_str())
            .collect()
    }

    pub fn edited_modules(&self, edits: &[ModuleEdit]) -> Result<Self> {
        let replacements: std::collections::HashMap<_, _> = edits
            .iter()
            .filter_map(|edit| edit.original.as_deref().map(|old| (old, edit.name.trim())))
            .collect();
        let used = self.used_modules();
        for name in &self.modules {
            if !replacements.contains_key(name.as_str()) && used.contains(name.as_str()) {
                return Err("This module is still in use.".into());
            }
        }
        let mut updated = self.clone();
        updated.modules = edits
            .iter()
            .map(|edit| edit.name.trim().to_owned())
            .collect();
        // Resolve each original value once so simultaneous swaps cannot cascade.
        for ticket in updated.tickets.iter_mut().chain(&mut updated.recycled) {
            if let Some(name) = replacements.get(ticket.module.as_str()) {
                (*name).clone_into(&mut ticket.module);
            }
        }
        for preset in &mut updated.presets {
            if let Some(value) = &mut preset.state.module_filter_mut().value
                && let Some(name) = replacements.get(value.as_str())
            {
                (*name).clone_into(value);
            }
        }
        updated.validate()?;
        Ok(updated)
    }
}

impl Document {
    pub fn upsert_ticket(&mut self, mut ticket: Ticket, today: chrono::NaiveDate) -> Result<()> {
        let previous = self.tickets.iter().find(|old| old.key == ticket.key);
        ticket.update_completion(previous, today);
        ticket.id = ticket.id.trim().to_owned();
        ticket.module = ticket.module.trim().to_owned();
        if ticket.progress == 100 {
            ticket.flag = Flag::None;
        }
        ticket.validate_edit(&self.tickets)?;
        if let Some(existing) = self.tickets.iter_mut().find(|old| old.key == ticket.key) {
            *existing = ticket;
        } else {
            self.next_ticket_key = self
                .next_ticket_key
                .checked_add(1)
                .ok_or("No more ticket keys are available.")?;
            self.tickets.push(ticket);
        }
        #[cfg(windows)]
        {
            self.draft = None;
        }
        Ok(())
    }

    pub(crate) fn validate(&self) -> Result<()> {
        self.validate_productivity()?;
        if self.schema_version != 1 {
            return Err("Unsupported data format version.".into());
        }
        if self.next_ticket_key == 0 {
            return Err("Invalid next ticket key.".into());
        }
        {
            if self.modules.len() > MAX_MODULES {
                return Err("Maximum 256 modules.".into());
            }
            let mut names = HashSet::new();
            for name in &self.modules {
                if name.chars().nth(MAX_MODULE_CHARS).is_some() {
                    return Err("Module names cannot exceed 128 characters.".into());
                }
                if name.trim().is_empty()
                    || name.trim() != name
                    || name.chars().any(char::is_control)
                    || !names.insert(name.to_lowercase())
                {
                    return Err("Enter unique, nonempty module names.".into());
                }
            }
        }
        let mut keys = HashSet::new();
        let mut ids = HashSet::new();
        for ticket in &self.tickets {
            if ticket.key == 0 || ticket.key >= self.next_ticket_key || !keys.insert(ticket.key) {
                return Err("Invalid or duplicate internal ticket key.".into());
            }
            ticket.validate_fields()?;
            if !ids.insert(ticket.normalized_id()) {
                return Err("This Ticket ID already exists.".into());
            }
        }
        {
            for ticket in &self.recycled {
                if ticket.key == 0 || ticket.key >= self.next_ticket_key || !keys.insert(ticket.key)
                {
                    return Err("Invalid recycled ticket key.".into());
                }
                ticket.validate_fields()?;
            }
            if let Some(draft) = &self.draft {
                let key = draft.ticket.key;
                if key != self.next_ticket_key && !self.tickets.iter().any(|t| t.key == key) {
                    return Err("Invalid draft ticket key.".into());
                }
                draft.ticket.validate_calendar_dates()?;
            }
        }
        let mut names = HashSet::new();
        for preset in &self.presets {
            let name = preset.name.trim().to_lowercase();
            if name.is_empty() || !names.insert(name) {
                return Err("Invalid or duplicate saved filter name.".into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticket_edits_preserve_keys_and_reject_duplicates_without_mutation() -> Result<()> {
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 14).ok_or("Invalid test date")?;
        let mut document = Document::default();
        let mut ticket = Ticket::new(document.next_ticket_key, today);
        ticket.id = "  ABC-1 ".into();
        ticket.module = " Payment ".into();
        ticket.description = "Check invoice".into();
        document.upsert_ticket(ticket, today)?;
        let mut edit = document.tickets[0].clone();
        assert_eq!(edit.id, "ABC-1");
        assert_eq!(edit.module, "Payment");
        edit.progress = 100;
        edit.flag = Flag::Blocked;
        document.upsert_ticket(edit, today)?;
        assert_eq!(document.tickets[0].completed_on, Some(today));
        assert_eq!(document.tickets[0].flag, Flag::None);
        let mut duplicate = document.tickets[0].clone();
        duplicate.key = document.next_ticket_key;
        duplicate.id = "abc-1".into();
        assert!(document.upsert_ticket(duplicate, today).is_err());
        assert_eq!(document.next_ticket_key, 2);
        assert_eq!(document.tickets.len(), 1);
        document.validate()
    }
}
