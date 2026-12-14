use crate::{
    domain::model::{Flag, Ticket},
    domain::views::{View, ViewState, matching_rows},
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
    use crate::domain::model::Details;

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

#[cfg(any(windows, test))]
pub fn daily_logs(tickets: &[Ticket], date: NaiveDate) -> String {
    let mut sections = String::new();
    let mut total = 0u64;
    for ticket in tickets {
        let mut entries = ticket
            .development_log
            .iter()
            .filter(|e| e.timestamp.date_naive() == date)
            .peekable();
        if entries.peek().is_none() {
            continue;
        }
        let _ = writeln!(sections, "\n## {} · {}", ticket.id, ticket.module);
        for entry in entries {
            total += u64::from(entry.work.minutes);
            let _ = writeln!(
                sections,
                "\n### {} · {} · {} min\n\n{}",
                entry.timestamp.format("%H:%M"),
                entry.work.category.label(),
                entry.work.minutes,
                entry.markdown
            );
        }
    }
    if sections.is_empty() {
        sections.push_str("\nNo logged work for this date.\n");
    }
    format!(
        "# Daily status — {date}\n\nRecorded time: {} h {} min\n{sections}",
        total / 60,
        total % 60
    )
}

#[cfg(test)]
#[test]
fn daily_report_uses_recorded_local_date_and_preserves_markdown() {
    use crate::domain::model::{Category, Work};
    let date = NaiveDate::from_ymd_opt(2026, 12, 12).unwrap();
    let mut ticket = Ticket::new(1, date);
    ticket.id = "INC-22".into();
    ticket.remark = "undated".into();
    ticket.append_log(
        "**Fixed**",
        Work {
            category: Category::BugFix,
            minutes: 75,
        },
    );
    ticket.development_log[0].timestamp = "2026-12-12T00:01:00+07:00".parse().unwrap();
    ticket.append_log("yesterday", Default::default());
    ticket.development_log[1].timestamp = "2026-12-11T23:59:00+07:00".parse().unwrap();
    let old = serde_json::json!({"timestamp":"2026-12-12T09:15:00+07:00","markdown":"legacy log"});
    ticket
        .development_log
        .push(serde_json::from_value(old).unwrap());
    let report = daily_logs(&[ticket], date);
    for expected in [
        "INC-22",
        "1 h 15 min",
        "Bug fix",
        "**Fixed**",
        "General",
        "legacy log",
    ] {
        assert!(report.contains(expected));
    }
    for omitted in ["undated", "yesterday"] {
        assert!(!report.contains(omitted));
    }
}
