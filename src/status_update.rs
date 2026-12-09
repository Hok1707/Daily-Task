use crate::{
    model::{Flag, Ticket},
    views::{View, ViewState, matching_rows},
};
use chrono::NaiveDate;
use std::fmt::Write;

pub fn build_status_update(tickets: &[Ticket], today: NaiveDate) -> String {
    let active = matching_rows(tickets, &ViewState::new(View::Today), today);
    let deployments = matching_rows(tickets, &ViewState::new(View::Deployments), today);
    let sections = [
        (
            "In Progress",
            active
                .iter()
                .copied()
                .filter(|t| t.active(today) && t.flag == Flag::None)
                .collect::<Vec<_>>(),
        ),
        (
            "Blocked or Waiting",
            active
                .into_iter()
                .filter(|t| t.active(today) && t.flag != Flag::None)
                .collect(),
        ),
        ("Upcoming Deployments", deployments),
    ];
    let mut draft = format!("Status update — {today}\n");
    for (title, rows) in sections {
        let _ = writeln!(draft, "\n{title}");
        if rows.is_empty() {
            draft.push_str("None\n");
        }
        for ticket in rows {
            let id = ticket.id.replace(['\r', '\n'], " ");
            let _ = write!(draft, "- {id} · {}%", ticket.progress);
            if ticket.flag != Flag::None {
                let _ = write!(draft, " · {}", ticket.flag.label());
            }
            if let Some(date) = ticket.deployment {
                let _ = write!(draft, " · {date}");
            }
            if title == "Upcoming Deployments" {
                let readiness = ticket.details.readiness();
                if !readiness.is_empty() {
                    let _ = write!(draft, " · {readiness}");
                }
            }
            draft.push('\n');
        }
    }
    draft
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Details;

    #[test]
    fn report_contains_current_work_without_private_notes() {
        let today = chrono::Local::now().date_naive();
        let mut ticket = Ticket::new(1, today);
        ticket.id = "CHG-1".into();
        ticket.remark = "private notes".into();
        ticket.flag = Flag::Waiting;
        ticket.details = Details::new(true);
        ticket.deployment = Some(today);
        let draft = build_status_update(&[ticket], today);
        assert!(draft.contains("In Progress\nNone"));
        assert!(draft.contains("Blocked or Waiting\n- CHG-1"));
        assert!(draft.contains("Deployment approved"));
        assert!(!draft.contains("private notes"));
        assert_eq!(build_status_update(&[], today).matches("None").count(), 3);
    }
}
