use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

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

#[derive(Clone, Deserialize, Serialize)]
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

#[derive(Clone, Deserialize, Serialize)]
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
    pub progress: u8,
    pub flag: Flag,
    pub remark: String,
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
            progress: 0,
            flag: Flag::None,
            remark: String::new(),
        }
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
    pub fn validate_fields(&self) -> Result<(), &'static str> {
        if self.id.trim().is_empty() {
            return Err("Enter a Ticket ID.");
        }
        if self.description.trim().is_empty() {
            return Err("Enter a description.");
        }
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
