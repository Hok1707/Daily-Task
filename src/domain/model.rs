use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

pub(crate) fn supported_calendar_date(date: NaiveDate) -> bool {
    use chrono::Datelike;
    (1..=9999).contains(&date.year())
}

pub const CHECKLIST: [&str; 4] = [
    "Package ready",
    "Unit tests passed",
    "Deployment approved",
    "Rollback steps documented",
];

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub enum Step {
    #[default]
    Pending,
    Done,
    NotApplicable,
}
impl Step {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pending => "Pending",
            Self::Done => "Done",
            Self::NotApplicable => "Not applicable",
        }
    }
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
pub enum Details {
    Incident {
        root_cause: String,
        resolution: String,
    },
    Change {
        design: String,
        package: String,
        testing: String,
        #[serde(default)]
        checklist: [Step; 4],
    },
}
impl Details {
    pub fn new(change: bool) -> Self {
        if change {
            Self::Change {
                design: String::new(),
                package: String::new(),
                testing: String::new(),
                checklist: [Step::Pending; 4],
            }
        } else {
            Self::Incident {
                root_cause: String::new(),
                resolution: String::new(),
            }
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            Self::Incident { .. } => "Incident",
            Self::Change { .. } => "Change",
        }
    }
    pub fn populated(&self) -> bool {
        match self {
            Self::Incident {
                root_cause,
                resolution,
            } => !root_cause.is_empty() || !resolution.is_empty(),
            Self::Change {
                design,
                package,
                testing,
                checklist,
            } => {
                !design.is_empty()
                    || !package.is_empty()
                    || !testing.is_empty()
                    || checklist.iter().any(|s| *s != Step::Pending)
            }
        }
    }
    pub fn readiness(&self) -> String {
        match self {
            Self::Incident { .. } => String::new(),
            Self::Change { checklist, .. } => {
                let pending: Vec<_> = CHECKLIST
                    .into_iter()
                    .zip(checklist)
                    .filter_map(|(name, step)| (*step == Step::Pending).then_some(name))
                    .collect();
                if pending.is_empty() {
                    "Ready".into()
                } else {
                    format!("Pending: {}", pending.join(", "))
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq, Ord, PartialOrd)]
pub enum Flag {
    #[default]
    None,
    Blocked,
    Waiting,
}
impl Flag {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Blocked => "Blocked",
            Self::Waiting => "Waiting",
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Category {
    #[default]
    General,
    Investigation,
    Coding,
    Testing,
    Deployment,
    BugFix,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Investigation => "Investigation",
            Self::Coding => "Coding",
            Self::Testing => "Testing",
            Self::Deployment => "Deployment",
            Self::BugFix => "Bug fix",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Work {
    pub category: Category,
    pub minutes: u16,
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
pub struct LogEntry {
    #[serde(default)]
    pub work: Work,
    pub timestamp: chrono::DateTime<chrono::FixedOffset>,
    pub markdown: String,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum Priority {
    Low,
    #[default]
    Normal,
    High,
    Urgent,
}
impl Priority {
    pub fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Normal => "Normal",
            Self::High => "High",
            Self::Urgent => "Urgent",
        }
    }
}

#[derive(Clone, PartialEq, Deserialize, Serialize)]
pub struct Ticket {
    pub key: u64,
    pub id: String,
    pub description: String,
    pub details: Details,
    pub business_flow: String,
    pub module: String,
    pub start: NaiveDate,
    pub due: Option<NaiveDate>,
    pub deployment: Option<NaiveDate>,
    #[serde(default)]
    pub plan: crate::domain::deployment::Plan,
    pub progress: u8,
    pub flag: Flag,
    pub remark: String,
    #[serde(default)]
    pub priority: Priority,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_on: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub development_log: Vec<LogEntry>,
}
impl Ticket {
    pub fn new(key: u64, start: NaiveDate) -> Self {
        Self {
            key,
            id: String::new(),
            description: String::new(),
            details: Details::new(false),
            business_flow: String::new(),
            module: String::new(),
            start,
            due: None,
            deployment: None,
            plan: Default::default(),
            progress: 0,
            flag: Flag::None,
            remark: String::new(),
            priority: Priority::default(),
            completed_on: None,
            development_log: Vec::new(),
        }
    }
    #[cfg(any(windows, test))]
    pub fn append_log(&mut self, draft: &str, work: Work) {
        if work.minutes > 0 || !draft.trim().is_empty() {
            self.development_log.push(LogEntry {
                timestamp: chrono::Local::now().fixed_offset(),
                markdown: draft.to_owned(),
                work,
            });
        }
    }

    #[cfg(any(windows, test))]
    pub fn change_log_entry(&mut self, index: usize, replacement: Option<String>) {
        let legacy = !self.remark.is_empty();
        if legacy && index == 0 {
            self.remark = replacement.unwrap_or_default();
            return;
        }
        let slot = index - usize::from(legacy);
        if let Some(markdown) = replacement {
            self.development_log[slot].markdown = markdown;
        } else {
            self.development_log.remove(slot);
        }
    }

    // Keep the original JSON field as the first entry. Older backups have no timestamp.
    #[cfg(any(windows, test))]
    pub fn log_entries(&self) -> impl Iterator<Item = (Option<String>, &str)> {
        (!self.remark.is_empty())
            .then_some((None, self.remark.as_str()))
            .into_iter()
            .chain(self.development_log.iter().map(|entry| {
                (
                    Some(entry.timestamp.format("%Y-%m-%d %H:%M:%S %:z").to_string()),
                    entry.markdown.as_str(),
                )
            }))
    }

    pub fn log_text(&self) -> String {
        use std::fmt::Write;
        let mut text = self.remark.clone();
        for entry in &self.development_log {
            if !text.is_empty() {
                text.push_str("\n\n");
            }
            let _ = write!(
                text,
                "{} · {} · {} min",
                entry.timestamp.format("%Y-%m-%d %H:%M:%S %:z"),
                entry.work.category.label(),
                entry.work.minutes
            );
            if !entry.markdown.is_empty() {
                text.push('\n');
                text.push_str(&entry.markdown);
            }
        }
        text
    }

    pub fn status(&self) -> &'static str {
        match (self.progress, self.flag) {
            (100, _) => "Completed",
            (_, Flag::Blocked) => "Blocked",
            (_, Flag::Waiting) => "Waiting",
            (0, _) => "Not started",
            _ => "In Progress",
        }
    }
    pub fn set_status(&mut self, status: &str) {
        self.flag = match status {
            "Blocked" => Flag::Blocked,
            "Waiting" => Flag::Waiting,
            _ => Flag::None,
        };
        self.progress = match status {
            "Completed" => 100,
            "Not started" => 0,
            "In Progress" => self.progress.clamp(1, 99),
            _ if self.progress == 100 => 0,
            _ => self.progress,
        };
    }
    pub fn matches_search(&self, query: &str) -> bool {
        let contains = |s: &str| s.to_lowercase().contains(query);
        if [
            &self.id,
            &self.description,
            &self.module,
            &self.remark,
            &self.business_flow,
            &self.plan.version,
            &self.plan.sql,
            &self.plan.rollback,
        ]
        .iter()
        .any(|v| contains(v))
            || [
                self.details.label(),
                self.priority.label(),
                self.status(),
                self.flag.label(),
            ]
            .into_iter()
            .any(contains)
            || contains(self.plan.environment.label())
            || self.deployment.is_some_and(|d| contains(&d.to_string()))
            || self.plan.history.iter().any(|e| {
                contains(&e.version)
                    || contains(e.environment.label())
                    || contains(&e.scheduled.to_string())
            })
            || self.development_log.iter().any(|e| contains(&e.markdown))
        {
            return true;
        }
        match &self.details {
            Details::Incident {
                root_cause,
                resolution,
            } => [root_cause, resolution].into_iter().any(|v| contains(v)),
            Details::Change {
                design,
                package,
                testing,
                ..
            } => [design, package, testing].into_iter().any(|v| contains(v)),
        }
    }

    pub fn update_completion(&mut self, previous: Option<&Self>, today: NaiveDate) {
        self.completed_on = match (self.progress, previous) {
            (100, Some(old)) if old.progress == 100 => old.completed_on,
            (100, _) => Some(today),
            _ => None,
        };
    }

    pub fn validate_edit(&self, existing: &[Ticket]) -> Result<(), &'static str> {
        // Preserve legacy names during unrelated edits and backup round trips.
        if self
            .module
            .chars()
            .nth(crate::domain::document::MAX_MODULE_CHARS)
            .is_some()
            && !existing
                .iter()
                .any(|old| old.key == self.key && old.module == self.module)
        {
            return Err("Module names cannot exceed 128 characters.");
        }
        self.validate(existing)
    }

    pub fn validate(&self, existing: &[Ticket]) -> Result<(), &'static str> {
        self.validate_fields()?;
        let id = self.normalized_id();
        if existing
            .iter()
            .any(|t| t.key != self.key && t.normalized_id() == id)
        {
            return Err("This Ticket ID already exists.");
        }
        Ok(())
    }
    pub fn normalized_id(&self) -> String {
        self.id.trim().to_lowercase()
    }
    pub(crate) fn validate_calendar_dates(&self) -> Result<(), &'static str> {
        if [Some(self.start), self.due, self.deployment]
            .into_iter()
            .flatten()
            .all(supported_calendar_date)
        {
            Ok(())
        } else {
            Err("Ticket dates must use years 1 through 9999.")
        }
    }

    pub fn validate_fields(&self) -> Result<(), &'static str> {
        if self.id.trim().is_empty() {
            return Err("Enter a Ticket ID.");
        }
        if self.description.trim().is_empty() {
            return Err("Enter a description.");
        }
        self.validate_calendar_dates()?;
        if self.due.is_some_and(|date| date < self.start) {
            return Err("Due Date must be on or after Start Date.");
        }
        if self.progress > 100 {
            return Err("Progress must be from 0 to 100.");
        }
        if self.progress == 100 && self.flag != Flag::None {
            return Err("Completed tickets cannot have a flag.");
        }
        Ok(())
    }
    pub fn active(&self, today: NaiveDate) -> bool {
        self.start <= today && self.progress < 100
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_and_delete_log_entries_preserve_dates_and_order() {
        let mut ticket = Ticket::new(1, chrono::Local::now().date_naive());
        ticket.remark = "Legacy".into();
        ticket.append_log("First", Default::default());
        ticket.append_log("Second", Default::default());
        let timestamp = ticket.development_log[0].timestamp;
        ticket.change_log_entry(0, Some("Original".into()));
        ticket.change_log_entry(1, Some("**Edited**".into()));
        assert_eq!(ticket.remark, "Original");
        assert_eq!(ticket.development_log[0].timestamp, timestamp);
        ticket.change_log_entry(0, None);
        assert_eq!(ticket.log_entries().next().unwrap().1, "**Edited**");
        ticket.change_log_entry(0, None);
        assert_eq!(ticket.log_entries().next().unwrap().1, "Second");
        ticket.change_log_entry(0, None);
        assert_eq!(ticket.log_entries().count(), 0);
    }

    #[test]
    fn development_log_preserves_legacy_text_and_appends_once() {
        let mut old = Ticket::new(1, chrono::Local::now().date_naive());
        old.remark = "**Original** ខ្មែរ".into();
        let json = serde_json::to_string(&old).unwrap();
        assert!(!json.contains("development_log"));
        let mut ticket: Ticket = serde_json::from_str(&json).unwrap();
        ticket.append_log("  ", Default::default());
        ticket.append_log("- Fixed", Default::default());
        ticket.append_log("~~~\n  code\n~~~", Default::default());
        let saved: Ticket = serde_json::from_slice(&serde_json::to_vec(&ticket).unwrap()).unwrap();
        let entries: Vec<_> = saved.log_entries().collect();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0], (None, old.remark.as_str()));
        assert!(entries[1].0.is_some());
        assert_eq!(entries[1].1, "- Fixed");
        assert_eq!(entries[2].1, "~~~\n  code\n~~~");
        assert!(saved.log_text().starts_with(&old.remark));
    }

    #[test]
    fn completion_dates_follow_transitions_across_restarts() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let next = day.succ_opt().unwrap();
        let mut ticket = Ticket::new(1, day);
        ticket.progress = 100;
        ticket.update_completion(None, day);
        assert_eq!(ticket.completed_on, Some(day));
        let saved: Ticket = serde_json::from_slice(&serde_json::to_vec(&ticket).unwrap()).unwrap();
        ticket.update_completion(Some(&saved), next);
        assert_eq!(ticket.completed_on, Some(day));
        ticket.progress = 50;
        ticket.update_completion(Some(&saved), next);
        assert_eq!(ticket.completed_on, None);
        let reopened = ticket.clone();
        ticket.progress = 100;
        ticket.update_completion(Some(&reopened), next);
        assert_eq!(ticket.completed_on, Some(next));
    }

    #[test]
    fn validates_id_dates_and_progress() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let mut ticket = Ticket::new(1, today);
        ticket.id = "INC-1".into();
        ticket.description = "Investigate".into();
        let mut duplicate = ticket.clone();
        duplicate.key = 2;
        duplicate.id = " inc-1 ".into();
        assert!(ticket.validate(&[duplicate]).is_err());
        assert!(ticket.validate(&[ticket.clone()]).is_ok());
        ticket.progress = 101;
        assert!(ticket.validate(&[]).is_err());
        ticket.progress = 100;
        assert!(ticket.validate(&[]).is_ok());
        ticket.due = today.pred_opt();
        assert!(ticket.validate(&[]).is_err());
    }

    #[test]
    fn readiness_uses_only_checklist() {
        let mut ticket = Ticket::new(1, chrono::Local::now().date_naive());
        ticket.details = Details::new(true);
        assert_eq!(ticket.details.readiness().matches(',').count(), 3);
        ticket.progress = 100;
        assert!(ticket.details.readiness().starts_with("Pending"));
        if let Details::Change { checklist, .. } = &mut ticket.details {
            *checklist = [Step::Done, Step::NotApplicable, Step::Done, Step::Done];
        }
        assert_eq!(ticket.details.readiness(), "Ready");
    }
}
