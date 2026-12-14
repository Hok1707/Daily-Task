use crate::domain::model::Step;
#[cfg(any(windows, test))]
use crate::domain::model::{Details, Ticket};
use chrono::NaiveDate;
#[cfg(any(windows, test))]
use chrono::{Datelike, Months};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Environment {
    #[default]
    Unspecified,
    Dev,
    Sit,
    Uat,
    Prod,
}

impl Environment {
    #[cfg(any(windows, test))]
    pub const ALL: [Self; 5] = [
        Self::Unspecified,
        Self::Dev,
        Self::Sit,
        Self::Uat,
        Self::Prod,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Unspecified => "Unspecified",
            Self::Dev => "DEV",
            Self::Sit => "SIT",
            Self::Uat => "UAT",
            Self::Prod => "PROD",
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct DeploymentRecord {
    pub recorded_at: chrono::DateTime<chrono::FixedOffset>,
    pub scheduled: NaiveDate,
    pub environment: Environment,
    pub version: String,
    pub rolled_back: bool,
    pub checks: [Step; 2],
}

#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    pub environment: Environment,
    pub version: String,
    pub sql: String,
    pub rollback: String,
    pub checks: [Step; 2],
    pub history: Vec<DeploymentRecord>,
}

#[cfg(any(windows, test))]
impl Ticket {
    pub fn record_deployment(&mut self, rolled_back: bool) {
        if let Some(scheduled) = self.deployment {
            let plan = &mut self.plan;
            plan.history.push(DeploymentRecord {
                recorded_at: chrono::Local::now().fixed_offset(),
                scheduled,
                environment: plan.environment,
                version: plan.version.clone(),
                rolled_back,
                checks: plan.checks,
            });
        }
    }
    pub fn ready_percent(&self) -> Option<u32> {
        let Details::Change { checklist, .. } = &self.details else {
            return None;
        };
        let applicable = checklist
            .iter()
            .filter(|s| **s != Step::NotApplicable)
            .count();
        let done = checklist.iter().filter(|s| **s == Step::Done).count();
        Some((100 * done).checked_div(applicable).unwrap_or(100) as u32)
    }
}

#[cfg(any(windows, test))]
pub fn month_start(date: NaiveDate) -> NaiveDate {
    date.with_day(1).unwrap()
}
#[cfg(any(windows, test))]
pub fn adjacent_month(month: NaiveDate, next: bool) -> Option<NaiveDate> {
    let first = month_start(month);
    let date = if next {
        first.checked_add_months(Months::new(1))
    } else {
        first.checked_sub_months(Months::new(1))
    }?;
    crate::domain::model::supported_calendar_date(date).then_some(date)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar_and_history_preserve_scheduled_work() {
        let day = NaiveDate::from_ymd_opt(2028, 2, 29).unwrap();
        assert_eq!(adjacent_month(day, true).unwrap().month(), 3);
        assert!(adjacent_month(NaiveDate::from_ymd_opt(1, 1, 1).unwrap(), false).is_none());
        let mut ticket = Ticket::new(1, day);
        let mut legacy = serde_json::to_value(&ticket).unwrap();
        legacy.as_object_mut().unwrap().remove("plan");
        ticket = serde_json::from_value(legacy).unwrap();
        assert_eq!(month_start(day).day(), 1);
        assert_eq!(ticket.plan.environment.label(), "Unspecified");
        assert_eq!(Environment::ALL.len(), 5);
        assert_eq!(ticket.ready_percent(), None);
        ticket.details = Details::new(true);
        if let Details::Change { checklist, .. } = &mut ticket.details {
            *checklist = [
                Step::Done,
                Step::Pending,
                Step::NotApplicable,
                Step::NotApplicable,
            ];
        }
        assert_eq!(ticket.ready_percent(), Some(50));
        ticket.record_deployment(false);
        assert!(ticket.plan.history.is_empty());
        ticket.deployment = Some(day);
        ticket.plan.environment = Environment::Uat;
        ticket.plan.version = "1.2".into();
        ticket.record_deployment(false);
        ticket.plan.environment = Environment::Prod;
        ticket.plan.version = "1.3".into();
        ticket.record_deployment(true);
        let saved: Ticket = serde_json::from_slice(&serde_json::to_vec(&ticket).unwrap()).unwrap();
        assert_eq!(saved.plan.history.len(), 2);
        assert_eq!(saved.plan.history[0].version, "1.2");
        assert_eq!(saved.plan.history[0].environment, Environment::Uat);
        assert!(saved.plan.history[1].rolled_back);
    }
}
