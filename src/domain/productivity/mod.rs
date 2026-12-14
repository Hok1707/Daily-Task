pub(crate) mod folders;
#[cfg(test)]
mod tests;

use super::{
    document::Document,
    model::{LogEntry, Ticket, Work, supported_calendar_date},
};
use chrono::{Datelike, Local, Months, NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Productivity {
    pub folders: Vec<String>,
    pub notes: Vec<Note>,
    pub schedules: Vec<Schedule>,
    pub reminders: Vec<Reminder>,
    pub decisions: Vec<Decision>,
    pub timer: Option<Timer>,
}
impl Default for Productivity {
    fn default() -> Self {
        Self {
            folders: folders::starter_folders(),
            notes: Vec::new(),
            schedules: Vec::new(),
            reminders: Vec::new(),
            decisions: Vec::new(),
            timer: None,
        }
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Note {
    pub title: String,
    pub category: String,
    pub tags: String,
    pub body: String,
    pub favorite: bool,
    pub ticket: Option<u64>,
}
impl Note {
    pub fn matches(&self, query: &str) -> bool {
        if query.trim().is_empty() {
            return true;
        }
        let fields =
            [&self.title, &self.category, &self.tags, &self.body].map(|s| s.to_lowercase());
        query
            .to_lowercase()
            .split_whitespace()
            .all(|word| fields.iter().any(|f| f.contains(word)))
    }
}
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Frequency {
    #[default]
    Daily,
    Weekly,
    Monthly,
}
impl Frequency {
    pub fn label(self) -> &'static str {
        match self {
            Self::Daily => "Daily",
            Self::Weekly => "Weekly",
            Self::Monthly => "Monthly",
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Schedule {
    pub title: String,
    pub start: NaiveDate,
    pub frequency: Frequency,
    pub paused: bool,
    pub last: Option<NaiveDate>,
    #[serde(default)]
    pub resumed: Option<NaiveDate>,
}
impl Schedule {
    fn pending(&self, today: NaiveDate) -> Option<NaiveDate> {
        if self.paused || today < self.start {
            return None;
        }
        let date = match self.frequency {
            Frequency::Daily => today,
            Frequency::Weekly => {
                today - chrono::Duration::days((today - self.start).num_days() % 7)
            }
            Frequency::Monthly => {
                let delta = (today.year() - self.start.year()) * 12 + today.month() as i32
                    - self.start.month() as i32;
                let months = u32::try_from(delta).ok()?;
                let candidate = self.start.checked_add_months(Months::new(months))?;
                if candidate > today {
                    self.start
                        .checked_add_months(Months::new(months.checked_sub(1)?))?
                } else {
                    candidate
                }
            }
        };
        (self.last.is_none_or(|last| date > last) && self.resumed.is_none_or(|start| date >= start))
            .then_some(date)
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Reminder {
    pub title: String,
    pub at: NaiveDateTime,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AlertId {
    Custom(usize),
    Due(u64, NaiveDate),
}
pub struct Alert<'a> {
    pub id: AlertId,
    pub title: &'a str,
    pub at: NaiveDateTime,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Decision {
    key: u64,
    date: NaiveDate,
    until: Option<NaiveDateTime>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Timer {
    pub key: u64,
    pub since: Option<i64>,
    seconds: u64,
}
impl Timer {
    pub fn elapsed(&self, now: i64) -> u64 {
        self.seconds.saturating_add(
            self.since
                .map_or(0, |start| now.saturating_sub(start).max(0) as u64),
        )
    }
    pub fn toggle(&mut self, now: i64) {
        self.seconds = self.elapsed(now);
        self.since = if self.since.is_some() {
            None
        } else {
            Some(now)
        };
    }
}

impl Document {
    pub fn validate_productivity(&self) -> Result<(), &'static str> {
        let p = &self.productivity;
        if p.schedules.iter().any(|s| {
            s.title.trim().is_empty()
                || !supported_calendar_date(s.start)
                || s.last
                    .is_some_and(|d| d < s.start || !supported_calendar_date(d))
        }) || p
            .reminders
            .iter()
            .any(|r| r.title.trim().is_empty() || !supported_calendar_date(r.at.date()))
            || p.notes.iter().any(|n| n.title.trim().is_empty())
        {
            return Err("Invalid productivity data.");
        }
        if let Some(t) = &p.timer
            && (!self.tickets.iter().any(|ticket| ticket.key == t.key)
                || t.since
                    .is_some_and(|s| chrono::DateTime::from_timestamp(s, 0).is_none()))
        {
            return Err("Invalid timer.");
        }
        Ok(())
    }
    pub fn generate(&mut self, today: NaiveDate) -> Result<bool, &'static str> {
        // A recovered editor may still own the next ticket key.
        if self
            .draft
            .as_ref()
            .is_some_and(|d| d.ticket.key == self.next_ticket_key)
        {
            return Ok(false);
        }
        let mut changed = false;
        for s in &mut self.productivity.schedules {
            let Some(date) = s.pending(today) else {
                continue;
            };
            let key = self.next_ticket_key;
            let mut ticket = Ticket::new(key, date);
            ticket.id = format!("AUTO-{key}");
            while self
                .tickets
                .iter()
                .chain(&self.recycled)
                .any(|t| t.id.trim().eq_ignore_ascii_case(&ticket.id))
            {
                ticket.id.push('-')
            }
            ticket.description = s.title.clone();
            ticket.due = Some(date);
            self.next_ticket_key = key
                .checked_add(1)
                .ok_or("No more ticket keys are available.")?;
            self.tickets.push(ticket);
            s.last = Some(date);
            changed = true;
        }
        Ok(changed)
    }
    pub fn needs_generation(&self, today: NaiveDate) -> bool {
        self.productivity
            .schedules
            .iter()
            .any(|s| s.pending(today).is_some())
    }
    pub fn alerts(&self, now: NaiveDateTime) -> Vec<Alert<'_>> {
        let mut alerts: Vec<_> = self
            .productivity
            .reminders
            .iter()
            .enumerate()
            .filter(|(_, r)| r.at <= now)
            .map(|(i, r)| Alert {
                id: AlertId::Custom(i),
                title: &r.title,
                at: r.at,
            })
            .collect();
        let decisions: std::collections::HashMap<_, _> = self
            .productivity
            .decisions
            .iter()
            .map(|d| ((d.key, d.date), d.until))
            .collect();
        for ticket in &self.tickets {
            let Some(date) = ticket.due else { continue };
            if ticket.progress == 100 || date > now.date() {
                continue;
            }
            if let Some(until) = decisions.get(&(ticket.key, date))
                && until.is_none_or(|until| now < until)
            {
                continue;
            }
            alerts.push(Alert {
                id: AlertId::Due(ticket.key, date),
                title: &ticket.id,
                at: date.and_time(chrono::NaiveTime::MIN),
            });
        }
        alerts.sort_by_key(|a| a.at);
        alerts
    }
    pub fn snoozed(&self, now: NaiveDateTime) -> Vec<(NaiveDateTime, &str)> {
        self.productivity
            .decisions
            .iter()
            .filter_map(|d| {
                let until = d.until.filter(|u| *u > now)?;
                let ticket = self
                    .tickets
                    .iter()
                    .find(|t| t.key == d.key && t.progress < 100 && t.due == Some(d.date))?;
                Some((until, ticket.id.as_str()))
            })
            .collect()
    }
}
impl Document {
    pub fn respond(&mut self, id: AlertId, until: Option<NaiveDateTime>) {
        let p = &mut self.productivity;
        match id {
            AlertId::Custom(i) => {
                if let Some(r) = p.reminders.get_mut(i) {
                    if let Some(at) = until {
                        r.at = at
                    } else {
                        p.reminders.remove(i);
                    }
                }
            }
            AlertId::Due(key, date) => {
                p.decisions.retain(|d| d.key != key);
                p.decisions.push(Decision { key, date, until });
            }
        }
    }
    pub fn start_timer(&mut self, key: u64, now: i64) -> Result<(), &'static str> {
        if self.productivity.timer.is_some() {
            return Err("Stop the current timer first.");
        }
        if !self.tickets.iter().any(|t| t.key == key) {
            return Err("Ticket unavailable.");
        }
        self.productivity.timer = Some(Timer {
            key,
            since: Some(now),
            seconds: 0,
        });
        Ok(())
    }
    pub fn stop_timer(&mut self, now: i64) -> Result<(), &'static str> {
        let timer = self.productivity.timer.as_ref().ok_or("No active timer.")?;
        let seconds = timer.elapsed(now);
        let minutes = u16::try_from(seconds.div_ceil(60).max(1))
            .map_err(|_| "Timer exceeds the work log limit.")?;
        let t = self
            .tickets
            .iter_mut()
            .find(|t| t.key == timer.key)
            .ok_or("Ticket unavailable.")?;
        let timestamp = chrono::DateTime::from_timestamp(now, 0)
            .ok_or("Invalid timer.")?
            .with_timezone(&Local)
            .fixed_offset();
        t.development_log.push(LogEntry {
            timestamp,
            markdown: format!("Work timer · {}", duration(seconds)),
            work: Work {
                minutes,
                ..Default::default()
            },
        });
        self.productivity.timer = None;
        Ok(())
    }
    pub fn logged_minutes(&self, today: NaiveDate) -> u64 {
        self.tickets
            .iter()
            .flat_map(|t| &t.development_log)
            .filter(|e| e.timestamp.with_timezone(&Local).date_naive() == today)
            .map(|e| u64::from(e.work.minutes))
            .sum()
    }
}
pub fn duration(seconds: u64) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}
