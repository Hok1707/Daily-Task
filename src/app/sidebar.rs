use super::*;
use egui::{Align2, Rect, Sense, StrokeKind, vec2};
use productivity::Page;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Destination {
    Page(View),
    Overview,
    Productivity(Page),
    Toolbox,
    Inspector,
    Vault,
    Storage,
    #[cfg(windows)]
    Calendar,
    #[cfg(windows)]
    Analytics,
}

impl Destination {
    pub(super) const ALL: &'static [Self] = &[
        Self::Page(View::Today),
        Self::Page(View::All),
        Self::Overview,
        Self::Page(View::Deployments),
        #[cfg(windows)]
        Self::Calendar,
        Self::Productivity(Page::Knowledge),
        Self::Productivity(Page::Recurring),
        Self::Productivity(Page::Reminders),
        Self::Productivity(Page::Timer),
        Self::Toolbox,
        Self::Inspector,
        #[cfg(windows)]
        Self::Analytics,
        Self::Vault,
        Self::Storage,
    ];
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Page(View::Today) => "Dashboard",
            Self::Page(View::All) => "All Tickets",
            Self::Page(View::Deployments) => "Deployments",
            Self::Overview => "Work overview",
            Self::Productivity(p) => p.label(),
            Self::Toolbox => "Developer Toolbox",
            Self::Inspector => "WAR Inspector",
            Self::Vault => "Credential Vault",
            Self::Storage => "Storage settings",
            #[cfg(windows)]
            Self::Calendar => "Deployment Center",
            #[cfg(windows)]
            Self::Analytics => "Analytics",
        }
    }
}

impl Tracker {
    pub(super) fn has_sidebar(&self, ctx: &Context) -> bool {
        self.editor.is_none()
            && !self.vault_open
            && self.document.is_some()
            && ctx.content_rect().width() >= 900.
    }
    pub(super) fn navigate(&mut self, dest: Destination, _today: NaiveDate) {
        match dest {
            Destination::Page(view) => {
                self.view = ViewState::new(view);
                self.page = 0;
                self.today_group = None;
            }
            Destination::Overview => self.overview_open = true,
            Destination::Storage => self.open_storage(),
            Destination::Productivity(p) => self.productivity.page = Some(p),
            Destination::Toolbox => self.toolbox = Some(Default::default()),
            Destination::Inspector => self.inspector = Some(Default::default()),
            Destination::Vault => self.vault_open = self.vault.is_some(),
            #[cfg(windows)]
            Destination::Calendar => self.calendar = Some(deployment_center::Calendar::new(_today)),
            #[cfg(windows)]
            Destination::Analytics => self.insights.panel = Some(insights::Panel::Analytics),
        }
    }
    pub(super) fn sidebar(&mut self, ctx: &Context, today: NaiveDate) {
        if !self.has_sidebar(ctx) {
            return;
        }
        let small = self.preferences.sidebar_collapsed;
        let mut target = None;
        egui::SidePanel::left("workspace_navigation")
            .resizable(false)
            .exact_width(if small { 66. } else { 208. })
            .frame(
                egui::Frame::new()
                    .fill(ctx.style().visuals.window_fill)
                    .inner_margin(10),
            )
            .show(ctx, |ui| {
                let p = theme::palette(ui);
                let edge = ui.max_rect().right() + 9.;
                ui.painter()
                    .vline(edge, ui.clip_rect().y_range(), Stroke::new(1_f32, p.edge));
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(5.);
                    let label = tr(
                        ui,
                        if small {
                            "Expand sidebar"
                        } else {
                            "Collapse sidebar"
                        },
                    );
                    if item(ui, label, small, None, false).clicked() {
                        self.preferences.sidebar_collapsed = !small;
                        if self.store.is_some()
                            && data_dir()
                                .and_then(|dir| self.preferences.save(&dir))
                                .is_err()
                        {
                            self.notice = Some((true, "Unable to save display settings.".into()));
                        }
                        ctx.request_repaint();
                    }
                    ui.spacing_mut().item_spacing.y = 4.;
                    for &dest in Destination::ALL {
                        if dest == Destination::Vault && self.vault.is_none() {
                            continue;
                        }
                        let section = match dest {
                            Destination::Page(View::Today) => Some("Workspace"),
                            Destination::Page(View::Deployments) => Some("Release"),
                            Destination::Productivity(Page::Knowledge) => Some("Productivity"),
                            Destination::Toolbox => Some("Tools"),
                            Destination::Vault => Some("Personal"),
                            _ => None,
                        };
                        if let Some(heading) = section {
                            ui.add_space(12.);
                            if small {
                                ui.separator();
                            } else {
                                ui.horizontal(|ui| {
                                    ui.add_space(10.);
                                    ui.label(
                                        RichText::new(tr(ui, heading))
                                            .small()
                                            .color(p.muted)
                                            .strong(),
                                    );
                                });
                            }
                        }
                        if item(
                            ui,
                            tr(ui, dest.label()),
                            small,
                            Some(dest),
                            dest == Destination::Page(self.view.view),
                        )
                        .clicked()
                        {
                            target = Some(dest);
                        }
                    }
                });
            });
        if let Some(dest) = target {
            self.navigate(dest, today);
            ctx.request_repaint();
        }
    }
}

fn item(
    ui: &mut Ui,
    name: &str,
    small: bool,
    dest: Option<Destination>,
    selected: bool,
) -> egui::Response {
    let p = theme::palette(ui);
    let (r, response) = ui.allocate_exact_size(vec2(ui.available_width(), 44.), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, ui.is_enabled(), selected, name)
    });
    let painter = ui.painter();
    let color = if selected { p.link } else { p.ink };
    let fill = if selected {
        p.selected
    } else if response.hovered() {
        p.surface.lerp_to_gamma(p.selected, 0.6)
    } else {
        p.surface
    };
    painter.rect(
        r,
        8,
        fill,
        if response.has_focus() {
            Stroke::new(2_f32, p.link)
        } else {
            Stroke::NONE
        },
        StrokeKind::Inside,
    );
    if selected {
        painter.rect_filled(
            Rect::from_center_size(r.left_center() + vec2(3., 0.), vec2(3., 20.)),
            2,
            p.link,
        );
    }
    let c = if small {
        r.center()
    } else {
        r.left_center() + vec2(21., 0.)
    };
    let pen = Stroke::new(1.6_f32, color);
    let line = |x, y, a, b| {
        painter.line_segment([c + vec2(x, y), c + vec2(a, b)], pen);
    };
    let outline = |x, y, w, h| {
        painter.rect_stroke(
            Rect::from_center_size(c + vec2(x, y), vec2(w, h)),
            2,
            pen,
            StrokeKind::Middle,
        );
    };
    match dest {
        None => {
            outline(0., 0., 18., 15.);
            line(-3., -7., -3., 7.);
            let d = if small { 1. } else { -1. };
            line(3. - d * 2., -3., 3. + d, 0.);
            line(3. + d, 0., 3. - d * 2., 3.);
        }
        Some(Destination::Page(View::Today)) => {
            for x in [-5., 5.] {
                for y in [-5., 5.] {
                    outline(x, y, 6., 6.);
                }
            }
        }
        Some(Destination::Page(View::All)) => {
            for y in [-6., 0., 6.] {
                line(-8., y, -6., y);
                line(-3., y, 8., y);
            }
        }
        Some(Destination::Overview) => {
            painter.circle_stroke(c, 8., pen);
            line(0., -5., 0., 0.);
            line(0., 0., 4., 2.);
        }
        Some(Destination::Page(View::Deployments)) => {
            line(-7., 7., 7., -7.);
            line(-4., -7., 7., -7.);
            line(7., -7., 7., 4.);
        }
        Some(Destination::Productivity(page)) => match page {
            Page::Knowledge => {
                outline(0., 0., 18., 14.);
                line(0., -7., 0., 7.);
            }
            Page::Recurring => {
                line(-8., -5., 8., -5.);
                line(4., -9., 8., -5.);
                line(4., -1., 8., -5.);
                line(-8., 5., 8., 5.);
                line(-8., 5., -4., 1.);
                line(-8., 5., -4., 9.);
            }
            Page::Reminders => {
                outline(0., 0., 15., 14.);
                line(-7., -2., 7., -2.);
                line(0., 1., 0., 4.);
            }
            Page::Timer => {
                painter.circle_stroke(c + vec2(0., 1.), 7., pen);
                line(0., 1., 4., -3.);
                line(-3., -9., 3., -9.);
            }
        },
        Some(Destination::Toolbox) => {
            outline(0., 2., 18., 13.);
            outline(0., -6., 8., 3.);
            line(-9., 1., 9., 1.);
            line(0., 0., 0., 4.);
        }
        Some(Destination::Inspector) => {
            outline(0., 2., 16., 12.);
            outline(0., -6., 18., 4.);
            line(-3., 0., 3., 0.);
        }
        Some(Destination::Storage) => {
            outline(0., -5., 17., 7.);
            outline(0., 5., 17., 7.);
            line(4., -5., 6., -5.);
            line(4., 5., 6., 5.);
        }
        Some(Destination::Vault) => {
            outline(0., 3., 15., 11.);
            outline(0., -5., 9., 6.);
            line(0., 2., 0., 5.);
        }
        #[cfg(windows)]
        Some(Destination::Calendar) => {
            outline(0., 1., 16., 15.);
            line(-8., -2., 8., -2.);
            for d in [-5., 5.] {
                line(d, -9., d, -5.);
            }
        }
        #[cfg(windows)]
        Some(Destination::Analytics) => {
            for (x, y) in [(-6., 1.), (0., -4.), (6., -8.)] {
                line(x, 8., x, y);
            }
        }
    }
    if !small {
        painter.text(
            r.left_center() + vec2(41., 0.),
            Align2::LEFT_CENTER,
            name,
            FontId::proportional(14.),
            color,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sidebar_changes_width_and_navigation_resets_ticket_filters() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        let mut tracker = Tracker::empty(Preferences::default());
        tracker.document = Some(Document::default());
        let ctx = Context::default();
        for (collapsed, expected) in [(false, 208.), (true, 66.), (false, 208.)] {
            tracker.preferences.sidebar_collapsed = collapsed;
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                tracker.sidebar(ctx, today);
                assert_eq!(ctx.available_rect().left(), expected);
            });
        }
        tracker.page = 4;
        tracker.today_group = Some(TodayGroup::Overdue);
        tracker.view.filters[0].min = "ticket".into();
        tracker.navigate(Destination::Page(View::Deployments), today);
        assert_eq!(tracker.page, 0);
        assert!(tracker.today_group.is_none());
        assert!(tracker.view.filters[0].min.is_empty());
        assert!(tracker.view.view == View::Deployments);
    }
}
