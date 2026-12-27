//! The "About" window: what this is, where it lives, and its updates.
//!
//! A newer release is looked up once, when the app starts. It is offered, never
//! installed without a click; without a network, nothing is said.

use app_update::{App, Release, State, Updater};
use eframe::egui::{self, Align, Layout, RichText, Vec2};
use rust_i18n::t;

const PROJECT: &str = env!("CARGO_PKG_REPOSITORY");
/// Opens the #os_switcher channel.
const DISCORD: &str = "https://discord.gg/WdSRNZYfg3";

/// The About window and the updater behind it.
pub struct About {
    updater: Updater,
    open: bool,
}

impl About {
    /// Starts looking for a newer release.
    pub fn new(ctx: &egui::Context) -> Self {
        let arch = match std::env::consts::ARCH {
            "aarch64" => "arm64",
            arch => arch,
        };
        let app = App::new("Le-Syl21/os_switcher", env!("CARGO_PKG_VERSION"))
            .asset(format!(
                "os-switcher-gui-{{tag}}-{}-{}.{}",
                std::env::consts::OS,
                arch,
                if cfg!(windows) { "zip" } else { "tar.gz" }
            ))
            .binary("os-switcher-gui");
        let ctx = ctx.clone();
        let updater = Updater::new(app, move || ctx.request_repaint());
        updater.check();
        About {
            updater,
            open: false,
        }
    }

    /// The way in: "About", or the newer version when there is one.
    pub fn button(&mut self, ui: &mut egui::Ui) {
        let clicked = match self.updater.state().release() {
            Some(release) => ui
                .button(RichText::new(t!("update_out", version = release.version)).small())
                .clicked(),
            None => ui
                .link(RichText::new(t!("about")).small())
                .on_hover_text(concat!("OS Switcher ", env!("CARGO_PKG_VERSION")))
                .clicked(),
        };
        self.open |= clicked;
    }

    /// Draws the window when it is open.
    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        let modal = egui::Modal::new(egui::Id::unique("about")).show(ctx, |ui| {
            ui.set_width(320.0);
            ui.label(RichText::new("OS Switcher").size(18.0).strong());
            ui.label(
                RichText::new(format!(
                    "{} · {}",
                    env!("CARGO_PKG_VERSION"),
                    env!("CARGO_PKG_LICENSE")
                ))
                .small()
                .weak(),
            );
            ui.add_space(8.0);
            ui.hyperlink_to(t!("about_project"), PROJECT);
            ui.hyperlink_to(t!("about_discord"), DISCORD);
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            self.update(ui);
            ui.add_space(12.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(t!("close")).clicked() {
                    self.open = false;
                }
            });
        });
        if modal.should_close() {
            self.open = false;
        }
    }

    fn update(&mut self, ui: &mut egui::Ui) {
        match self.updater.state() {
            State::Idle | State::Checking => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t!("update_checking"));
                });
            }
            State::UpToDate => {
                ui.label(t!("update_none"));
            }
            State::CheckFailed(error) => {
                ui.label(t!("update_check_failed")).on_hover_text(error);
                if ui.button(t!("update_check")).clicked() {
                    self.updater.check();
                }
            }
            State::Available(release) => {
                ui.label(RichText::new(t!("update_out", version = release.version)).strong());
                self.offer(ui, &release);
            }
            State::Downloading(release, share) => {
                ui.label(t!("update_downloading", version = release.version));
                let bar = egui::ProgressBar::new(share.unwrap_or(0.0));
                ui.add(match share {
                    Some(_) => bar.show_percentage(),
                    None => bar.animate(true),
                });
            }
            State::Installing(release) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t!("update_installing", version = release.version));
                });
            }
            State::Installed(release) => {
                ui.label(t!("update_installed", version = release.version));
                if ui.button(t!("update_restart")).clicked() {
                    match self.updater.restart() {
                        Ok(()) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
                        // It is in place all the same: the next start is the new one.
                        Err(e) => eprintln!("restart: {e}"),
                    }
                }
            }
            State::InstallFailed(release, error) => {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    t!("update_failed", error = error),
                );
                self.offer(ui, &release);
            }
        }
    }

    /// Install it here, or get it from its page when that cannot work (a
    /// folder of the administrator, no file for this system).
    fn offer(&self, ui: &mut egui::Ui, release: &Release) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(12.0, 6.0);
            if release.installable {
                if ui.button(t!("update_install")).clicked() {
                    self.updater.install();
                }
                ui.hyperlink_to(t!("update_notes"), &release.page);
            } else {
                ui.hyperlink_to(t!("update_page"), &release.page);
            }
        });
    }
}
