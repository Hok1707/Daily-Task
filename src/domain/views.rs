use crate::domain::model::{Flag, Ticket};
use chrono::{Days, NaiveDate};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

pub const COLUMNS: [&str; 10] = [
    "Ticket ID",
    "Description",
    "Ticket Type",
    "Module",
    "Start Date",
    "Due Date",
    "Deployment Date",
    "Progress",
    "Flag",
    #[cfg(not(windows))]
    "Remark",
    #[cfg(windows)]
    "Development Log",
];

#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum View {
    #[default]
    Today,
    All,
    Deployments,
}
impl View {
    pub fn label(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::All => "All Tickets",
            Self::Deployments => "Upcoming Deployments",
        }
    }
    pub fn includes(self, ticket: &Ticket, today: NaiveDate) -> bool {
        match self {
            Self::Today => {
                ticket.active(today)
                    || ticket.due == Some(today)
                    || ticket.deployment == Some(today)
            }
            Self::All => true,
            Self::Deployments => ticket.deployment.is_some_and(|date| {
                date >= today
                    && date
                        <= today
                            .checked_add_days(Days::new(6))
                            .unwrap_or(NaiveDate::MAX)
            }),
        }
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub struct Filter {
    pub value: Option<String>,
    pub min: String,
    pub max: String,
    pub blank: bool,
}
#[derive(Clone, Deserialize, Serialize)]
pub struct ViewState {
    pub view: View,
    pub filters: [Filter; 10],
    pub sort: usize,
    pub descending: bool,
}
impl ViewState {
    #[cfg(any(windows, test))]
    pub(crate) fn module_filter_mut(&mut self) -> &mut Filter {
        &mut self.filters[3]
    }

    pub fn new(view: View) -> Self {
        Self {
            view,
            filters: Default::default(),
            sort: if view == View::Deployments { 6 } else { 5 },
            descending: false,
        }
    }
}
#[derive(Clone, Deserialize, Serialize)]
pub struct Preset {
    pub name: String,
    pub state: ViewState,
}
pub fn cells(t: &Ticket) -> [String; 10] {
    [
        t.id.clone(),
        t.description.clone(),
        t.details.label().into(),
        t.module.clone(),
        t.start.to_string(),
        date_text(t.due),
        date_text(t.deployment),
        format!("{}%", t.progress),
        t.flag.label().into(),
        t.log_text(),
    ]
}
fn date_text(date: Option<NaiveDate>) -> String {
    date.map(|value| value.to_string()).unwrap_or_default()
}

pub fn matching_rows<'a>(
    tickets: &'a [Ticket],
    state: &ViewState,
    today: NaiveDate,
) -> Vec<&'a Ticket> {
    scoped_rows(tickets, state, today, None)
}

pub fn scoped_rows<'a>(
    tickets: &'a [Ticket],
    state: &ViewState,
    today: NaiveDate,
    group: Option<TodayGroup>,
) -> Vec<&'a Ticket> {
    let mut rows: Vec<_> = tickets
        .iter()
        .filter(|ticket| {
            state.view.includes(ticket, today)
                && (state.view != View::Today
                    || group.is_none_or(|group| group.includes(ticket, today)))
                && state.filters.iter().zip(cells(ticket)).enumerate().all(
                    |(column, (f, value))| match column {
                        0 | 1 | 9 => value.to_lowercase().contains(&f.min.trim().to_lowercase()),
                        2 | 3 | 8 => f.value.as_ref().is_none_or(|v| v == &value),
                        4..=6 => {
                            if f.blank {
                                return value.is_empty();
                            }
                            within(
                                NaiveDate::parse_from_str(&value, "%Y-%m-%d").ok(),
                                &f.min,
                                &f.max,
                            )
                        }
                        7 => within(Some(ticket.progress), &f.min, &f.max),
                        _ => true,
                    },
                )
        })
        .collect();
    rows.sort_by(|a, b| {
        let column = state.sort;
        let missing = match column {
            5 => a.due.is_none().cmp(&b.due.is_none()),
            6 => a.deployment.is_none().cmp(&b.deployment.is_none()),
            _ => Ordering::Equal,
        };
        if !missing.is_eq() {
            return missing;
        }
        let order = match column {
            4 => a.start.cmp(&b.start),
            5 => a.due.cmp(&b.due),
            6 => a.deployment.cmp(&b.deployment),
            7 => a.progress.cmp(&b.progress),
            0..=9 => cells(a)[column]
                .to_lowercase()
                .cmp(&cells(b)[column].to_lowercase()),
            _ => Ordering::Equal,
        };
        (if state.descending {
            order.reverse()
        } else {
            order
        })
        .then_with(|| a.id.cmp(&b.id))
    });
    rows
}
fn within<T: Ord + std::str::FromStr>(value: Option<T>, min: &str, max: &str) -> bool {
    if min.trim().is_empty() && max.trim().is_empty() {
        return true;
    }
    value.is_some_and(|value| {
        (min.trim().is_empty() || min.trim().parse::<T>().is_ok_and(|low| value >= low))
            && (max.trim().is_empty() || max.trim().parse::<T>().is_ok_and(|high| value <= high))
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TodayGroup {
    Active,
    Overdue,
    BlockedOrWaiting,
    DueToday,
    DeployingToday,
}

impl TodayGroup {
    pub const ALL: [Self; 5] = [
        Self::Active,
        Self::Overdue,
        Self::BlockedOrWaiting,
        Self::DueToday,
        Self::DeployingToday,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Overdue => "Overdue",
            Self::BlockedOrWaiting => "Blocked or Waiting",
            Self::DueToday => "Due Today",
            Self::DeployingToday => "Deploying Today",
        }
    }

    fn includes(self, ticket: &Ticket, today: NaiveDate) -> bool {
        match self {
            Self::Active => ticket.active(today),
            Self::Overdue => ticket.progress < 100 && ticket.due.is_some_and(|due| due < today),
            Self::BlockedOrWaiting => ticket.active(today) && ticket.flag != Flag::None,
            Self::DueToday => ticket.due == Some(today),
            Self::DeployingToday => ticket.deployment == Some(today),
        }
    }

    pub fn count(self, tickets: &[Ticket], today: NaiveDate) -> usize {
        tickets
            .iter()
            .filter(|ticket| View::Today.includes(ticket, today) && self.includes(ticket, today))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn today_card_counts_match_their_rows_and_combine_with_column_filters() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let mut blocked = Ticket::new(1, today.pred_opt().unwrap());
        blocked.id = "INC-1".into();
        blocked.flag = Flag::Blocked;
        blocked.due = today.pred_opt();
        let mut waiting = Ticket::new(2, today);
        waiting.id = "CHG-2".into();
        waiting.flag = Flag::Waiting;
        waiting.due = Some(today);
        let mut completed = Ticket::new(3, today);
        completed.id = "CHG-3".into();
        completed.progress = 100;
        completed.deployment = Some(today);
        let future = Ticket::new(4, today.succ_opt().unwrap());
        let tickets = [blocked, waiting, completed, future];
        let mut state = ViewState::new(View::Today);

        for (group, expected) in
            TodayGroup::ALL
                .into_iter()
                .zip([&[1, 2][..], &[1], &[1, 2], &[2], &[3]])
        {
            let rows = scoped_rows(&tickets, &state, today, Some(group));
            assert_eq!(group.count(&tickets, today), expected.len());
            assert_eq!(
                rows.iter().map(|ticket| ticket.key).collect::<Vec<_>>(),
                expected
            );
        }

        state.filters[0].min = "CHG".into();
        let group = Some(TodayGroup::BlockedOrWaiting);
        assert_eq!(scoped_rows(&tickets, &state, today, group)[0].key, 2);
        assert_eq!(
            scoped_rows(&tickets, &ViewState::new(View::All), today, group).len(),
            4
        );
    }

    #[test]
    fn saved_filter_matches_imported_development_log() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let mut ticket = Ticket::new(1, today);
        ticket.remark = "Original".into();
        ticket.append_log("Follow up", Default::default());
        let mut state = ViewState::new(View::All);
        state.filters[9].min = "follow up".into();
        let json = serde_json::to_vec(&(state, [ticket])).unwrap();
        let (state, tickets): (ViewState, Vec<Ticket>) = serde_json::from_slice(&json).unwrap();
        assert_eq!(matching_rows(&tickets, &state, today).len(), 1);
        assert!(cells(&tickets[0])[9].contains("Original"));
    }

    #[test]
    fn every_ticket_column_can_exclude_a_row() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let mut ticket = Ticket::new(1, today);
        ticket.id = "INC-1".into();
        ticket.description = "Investigate".into();
        ticket.module = "Payments".into();
        ticket.due = Some(today);
        ticket.deployment = Some(today);
        ticket.remark = "Check with Support".into();
        let tickets = [ticket];
        assert_eq!(
            matching_rows(&tickets, &ViewState::new(View::All), today).len(),
            1
        );
        for index in 0..COLUMNS.len() {
            let mut state = ViewState::new(View::All);
            let filter = &mut state.filters[index];
            match index {
                2 | 3 | 8 => filter.value = Some("Other".into()),
                4..=6 => filter.min = "2026-12-10".into(),
                7 => filter.min = "1".into(),
                _ => filter.min = "unmatched".into(),
            }
            assert!(
                matching_rows(&tickets, &state, today).is_empty(),
                "{}",
                COLUMNS[index]
            );
        }
    }

    #[test]
    fn dashboard_boundaries_and_combined_filters() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let mut first = Ticket::new(1, today);
        first.id = "CHG-1".into();
        first.due = Some(today);
        first.deployment = Some(today);
        first.progress = 100;
        let mut sixth = Ticket::new(2, today);
        sixth.deployment = today.checked_add_days(Days::new(6));
        sixth.due = today.pred_opt();
        let mut seventh = Ticket::new(3, today.succ_opt().unwrap());
        seventh.deployment = today.checked_add_days(Days::new(7));
        let tickets = [first, sixth, seventh];
        assert_eq!(
            TodayGroup::ALL.map(|group| group.count(&tickets, today)),
            [1, 1, 0, 1, 1]
        );
        assert_eq!(
            matching_rows(&tickets, &ViewState::new(View::Today), today).len(),
            2
        );
        let mut view = ViewState::new(View::Deployments);
        assert_eq!(matching_rows(&tickets, &view, today).len(), 2);
        view.filters[0].min = "chg".into();
        view.filters[7].min = "100".into();
        assert_eq!(matching_rows(&tickets, &view, today)[0].key, 1);
        view.filters[5].blank = true;
        assert!(matching_rows(&tickets, &view, today).is_empty());
    }
}
