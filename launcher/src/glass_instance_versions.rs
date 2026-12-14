//! The instance dialog's Version section for Horizon (`glass_instance.rs`): the Minecraft version
//! when the release list names them (#23669), the channel, and the engine version, each picker
//! opening as the Versions page's darker fold.
use super::*;
use crate::glass_ui::{self as ui, white};
use glass_instance::{choice_text, list_box, list_choice, section, tick};
use horizon_launcher::instances::Channel;
use horizon_theme::glass::{fill, ink, radius};

/// A picker in the Versions page's fold style: `label` and a turning chevron on a 44 px head, and
/// opened, `list` in a darker fold under it, both in one rounded frame.
fn fold(
    id: &'static str,
    label: String,
    open: bool,
    list: Stateful<Div>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    t: &Theme,
) -> Div {
    let head = keyboard(
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .h(px(44.))
            .px(px(14.))
            .cursor_pointer()
            .child(
                ui::text(14., FontWeight::MEDIUM, ink::FULL)
                    .min_w_0()
                    .truncate()
                    .child(label),
            )
            .child(
                ui::icon("arrow-down-01", 16., white(ink::NOTE)).with_transformation(
                    gpui::Transformation::rotate(gpui::radians(if open {
                        std::f32::consts::PI
                    } else {
                        0.
                    })),
                ),
            )
            .on_click(on_click),
        t,
    );
    div()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(radius::ROW))
        .border_1()
        .border_color(white(ui::edge::REST))
        .bg(white(if open { fill::ACTIVE } else { 0.06 }))
        .child(head)
        .when(open, |d| {
            d.child(
                div()
                    .p(px(6.))
                    .bg(gpui::black().opacity(0.25))
                    .child(list.bg(gpui::transparent_black())),
            )
        })
}

impl Launcher {
    /// Horizon's version. When the release list names Minecraft versions (#23669), first which one:
    /// the newest offers the channel (Stable or Nightly) and its builds under "Latest" (which follows
    /// each new one); an earlier one offers only its own builds, and picking it pins its newest. Then
    /// the engine version: a fold of the builds, newest first. Any pick is kept, and installed on
    /// Create when it isn't yet.
    pub(super) fn horizon_versions(&mut self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let soft = self.look.accent_soft;
        let Some(d) = self.instances.dialog.as_ref() else {
            return div();
        };
        let (channel, pin) = (d.channel, d.pin.clone());
        let (open, minecraft_open) = (self.version_menu, self.minecraft_menu);
        let stable = self.stable_builds();
        let all = self.horizon_choices();
        let releases: &[Release] = match &self.releases {
            Load::Ready(r) => r,
            _ => &[],
        };
        let groups = horizon_launcher::version_groups::groups(releases);
        let minecraft_of = |tag: &str| {
            releases
                .iter()
                .find(|r| r.tag == tag)
                .and_then(|r| r.minecraft.as_deref())
                .and_then(horizon_launcher::version_groups::name)
                .map(str::to_owned)
        };
        // The earlier Minecraft version the pinned build plays, if it plays one.
        let earlier = groups.as_ref().and_then(|g| {
            let pinned = minecraft_of(pin.as_deref()?)?;
            g.earlier.iter().find(|e| e.minecraft == pinned).cloned()
        });
        let nightly = |tag: &String| horizon_launcher::nightly::date_of(tag).is_some();
        let current = groups.as_ref().map(|g| g.current.minecraft.clone());
        // This version's builds: an earlier one's own, else the channel's of the current one.
        let builds: Vec<String> = match &earlier {
            Some(group) => group
                .builds
                .iter()
                .map(|&i| releases[i].tag.clone())
                .collect(),
            None => match channel {
                Channel::Stable => stable.iter().map(|b| b.tag.clone()).collect::<Vec<_>>(),
                Channel::Nightly => all
                    .iter()
                    .filter(|t| nightly(t))
                    .cloned()
                    .collect::<Vec<_>>(),
            }
            .into_iter()
            .filter(|tag| current.is_none() || minecraft_of(tag) == current)
            .collect(),
        };
        // Developer and imported builds, builds of no known version, and a kept one not listed.
        let mut others: Vec<String> = all
            .into_iter()
            .filter(|t| {
                !builds.contains(t)
                    && (!nightly(t) || (current.is_some() && minecraft_of(t).is_none()))
            })
            .collect();
        if earlier.is_some() {
            others.clear();
        }
        if let Some(p) = pin
            .as_ref()
            .filter(|p| !builds.contains(p) && !others.contains(p))
        {
            others.push(p.clone());
        }
        let name = |tag: &str| match stable
            .iter()
            .find(|b| b.tag == tag && channel == Channel::Stable)
            .and_then(|b| b.week.as_deref())
        {
            Some(week) => trf(
                "Week of {date}",
                &[("date", &glass_versions::published(week, ""))],
            ),
            None => self.version_label(tag),
        };
        let row = |id: String, on: bool, title: String, note: String, pick: Option<String>| {
            list_choice(id, on, &t)
                .py(px(10.))
                .child(choice_text(title, note).flex_1())
                .child(tick(on, soft))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if let Some(d) = &mut this.instances.dialog {
                        d.pin = pick.clone();
                    }
                    this.version_menu = false;
                    this.minecraft_menu = false;
                    cx.notify();
                }))
        };
        // The Minecraft version, when the list names them: the current one and each earlier one.
        let minecraft = groups.as_ref().map(|g| {
            let chosen = earlier
                .as_ref()
                .map_or(g.current.minecraft.clone(), |e| e.minecraft.clone());
            let mut rows = vec![row(
                format!("instance-minecraft-{}", g.current.minecraft),
                earlier.is_none(),
                trf("Minecraft {version}", &[("version", &g.current.minecraft)]),
                tr("Latest").to_string(),
                None,
            )];
            for group in &g.earlier {
                let newest = &releases[group.builds[0]];
                rows.push(row(
                    format!("instance-minecraft-{}", group.minecraft),
                    earlier
                        .as_ref()
                        .is_some_and(|e| e.minecraft == group.minecraft),
                    trf("Minecraft {version}", &[("version", &group.minecraft)]),
                    trf(
                        "Last updated {date}",
                        &[("date", &glass_versions::published(&newest.date, ""))],
                    ),
                    Some(newest.tag.clone()),
                ));
            }
            fold(
                "instance-minecraft-menu",
                trf("Minecraft {version}", &[("version", &chosen)]),
                minecraft_open,
                list_box("instance-minecraft-list", 260.).children(rows),
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.minecraft_menu = !this.minecraft_menu;
                    this.version_menu = false;
                    cx.notify();
                }),
                &t,
            )
        });
        let this = cx.entity().downgrade();
        let segs = ui::segments(
            "instance-channel",
            &[(Channel::Stable, "Stable"), (Channel::Nightly, "Nightly")],
            channel,
            &t,
            move |pick, _, cx| {
                let _ = this.update(cx, |this, cx| {
                    if let Some(d) = this.instances.dialog.as_mut().filter(|d| d.channel != pick) {
                        // A kept build of the other channel would be odd: follow its latest.
                        d.channel = pick;
                        d.pin = None;
                    }
                    this.version_menu = false;
                    cx.notify();
                });
            },
        );
        let note = ui::text(13., FontWeight::NORMAL, ink::QUIET).child(match channel {
            Channel::Stable => tr("One build a week, fewer surprises"),
            Channel::Nightly => tr("Every day's build: newest, may break"),
        });
        let shown = pin
            .as_deref()
            .map_or_else(|| tr("Latest").to_string(), name);
        let details = self.followed_version(channel).map_or_else(
            || tr("No version installed").to_string(),
            |tag| {
                trf(
                    "Now {version}. Moves to each new one.",
                    &[("version", &name(&tag))],
                )
            },
        );
        // An earlier Minecraft version has no "Latest" to follow: its builds are all there is.
        let mut rows = Vec::new();
        if earlier.is_none() {
            rows.push(row(
                "horizon-version-latest".into(),
                pin.is_none(),
                tr("Latest").to_string(),
                details,
                None,
            ));
        }
        for tag in &builds {
            rows.push(row(
                format!("horizon-version-{tag}"),
                pin.as_ref() == Some(tag),
                name(tag),
                horizon_launcher::nightly::commit_of(tag)
                    .unwrap_or_default()
                    .to_string(),
                Some(tag.clone()),
            ));
        }
        let mut list = list_box("horizon-versions", 260.).children(rows);
        if !others.is_empty() {
            list = list.child(
                ui::text(12., FontWeight::MEDIUM, ink::QUIET)
                    .px(px(16.))
                    .pt(px(10.))
                    .pb(px(4.))
                    .child(tr("Other builds")),
            );
            for tag in &others {
                list = list.child(row(
                    format!("horizon-version-{tag}"),
                    pin.as_ref() == Some(tag),
                    self.version_label(tag),
                    String::new(),
                    Some(tag.clone()),
                ));
            }
        }
        if builds.is_empty() && others.is_empty() {
            let empty = match &self.releases {
                Load::Loading => tr("Loading releases…"),
                _ => tr("No version installed"),
            };
            list = list.child(
                ui::text(13., FontWeight::NORMAL, ink::QUIET)
                    .px(px(16.))
                    .py(px(10.))
                    .child(empty),
            );
        }
        let engine = fold(
            "horizon-version-menu",
            trf("Engine version: {label}", &[("label", &shown)]),
            open,
            list,
            cx.listener(|this, _: &ClickEvent, _, cx| {
                this.version_menu = !this.version_menu;
                this.minecraft_menu = false;
                cx.notify();
            }),
            &t,
        );
        let body = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(minecraft.map(|m| div().mb(px(6.)).child(m)))
            .when(earlier.is_none(), |d| {
                d.child(div().flex().child(segs)).child(note)
            })
            .child(div().mt(px(6.)).child(engine));
        section(tr("Version").into(), None, body)
    }
}
