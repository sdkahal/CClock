use crate::config::{Config, CustomColors};
use crate::theme::{self, ThemeKind};
use eframe::egui;

fn dial_label(id: &str) -> &'static str {
    match id {
        "analog" => "指针",
        "flip" => "翻页",
        _ => "数字",
    }
}

fn color_row(ui: &mut egui::Ui, name: &str, c: &mut egui::Color32) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(name);
        changed = ui.color_edit_button_srgba(c).changed();
    });
    changed
}

/// 设置面板。目前只有主题页，其他页 M4 再填。
pub fn settings_window(ctx: &egui::Context, open: &mut bool, cfg: &mut Config) {
    let mut is_open = *open;
    egui::Window::new("设置")
        .open(&mut is_open)
        .collapsible(false)
        .resizable(false)
        .default_width(430.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            egui::ComboBox::from_label("表盘")
                .selected_text(dial_label(&cfg.dial))
                .show_ui(ui, |ui| {
                    for (id, name) in [("digital", "数字"), ("analog", "指针"), ("flip", "翻页")] {
                        if ui.selectable_label(cfg.dial == id, name).clicked() {
                            cfg.dial = id.to_owned();
                        }
                    }
                });

            ui.separator();
            ui.label("主题预设");
            ui.horizontal_wrapped(|ui| {
                for k in ThemeKind::ALL {
                    if ui.selectable_label(cfg.theme == k.id(), k.label()).clicked() {
                        cfg.theme = k.id().to_owned();
                        cfg.custom = None;
                    }
                }
            });

            ui.separator();
            ui.label("颜色（改任一项会覆盖预设）");
            let mut pal = theme::resolve(cfg);
            let mut changed = false;
            changed |= color_row(ui, "背景", &mut pal.bg);
            changed |= color_row(ui, "主字（时间）", &mut pal.primary);
            changed |= color_row(ui, "辅字（日期）", &mut pal.secondary);
            changed |= color_row(ui, "强调（冒号/按钮）", &mut pal.accent);
            changed |= color_row(ui, "描边（卡片）", &mut pal.outline);
            if changed {
                cfg.custom = Some(CustomColors {
                    bg: Some(theme::to_hex(pal.bg)),
                    primary: Some(theme::to_hex(pal.primary)),
                    secondary: Some(theme::to_hex(pal.secondary)),
                    accent: Some(theme::to_hex(pal.accent)),
                    outline: Some(theme::to_hex(pal.outline)),
                });
            }

            ui.separator();
            ui.add(egui::Slider::new(&mut cfg.corner_radius, 0.0..=40.0).text("圆角（基准像素）"));
            ui.add(egui::Slider::new(&mut cfg.shadow, 0.0..=1.0).text("阴影强度"));

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("恢复该主题默认").clicked() {
                    cfg.custom = None;
                }
                ui.label(format!("当前：{}", ThemeKind::from_id(&cfg.theme).label()));
            });

            ui.separator();
            ui.horizontal(|ui| {
                ui.checkbox(&mut cfg.hour24, "24 小时制");
                ui.checkbox(&mut cfg.show_seconds, "显示秒");
                ui.checkbox(&mut cfg.show_date, "显示日期");
            });

            ui.add_space(6.0);
            ui.label(format!(
                "配置文件：{}",
                crate::config::exe_dir().join("CClock.toml").display()
            ));
            ui.label("F1 开关面板 · F2 切换表盘");
        });
    *open = is_open;
}
