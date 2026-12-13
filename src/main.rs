#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod license;

use eframe::egui::{self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::mpsc::{self, Receiver, TryRecvError}, time::Duration};

const BG: Color32 = Color32::from_rgb(14, 13, 19);
const SIDEBAR: Color32 = Color32::from_rgb(18, 17, 24);
const PANEL: Color32 = Color32::from_rgb(23, 21, 30);
const ACCENT: Color32 = Color32::from_rgb(151, 93, 222);
const HOVER: Color32 = Color32::from_rgb(177, 119, 242);
const TEXT: Color32 = Color32::from_rgb(239, 236, 245);
const MUTED: Color32 = Color32::from_rgb(151, 146, 165);
const BORDER: Color32 = Color32::from_rgb(45, 40, 58);
const GREEN: Color32 = Color32::from_rgb(105, 210, 160);
const RED: Color32 = Color32::from_rgb(232, 112, 112);

#[derive(Clone, Copy)]
struct Tab {
    name: &'static str,
    title: &'static str,
    group: &'static str,
    icon: &'static str,
}
const TABS: &[Tab] = &[
    Tab { name:"Combat", title:"Aim Assistance", group:"COMBAT", icon:"target" },
    Tab { name:"Triggerbot", title:"Triggerbot", group:"COMBAT", icon:"target" },
    Tab { name:"Advanced", title:"Advanced", group:"COMBAT", icon:"sliders" },
    Tab { name:"Rage", title:"Rage", group:"COMBAT", icon:"target" },
    Tab { name:"Spinbot", title:"Spinbot", group:"COMBAT", icon:"radar" },
    Tab { name:"Visuals", title:"Visuals", group:"VISUALS", icon:"eye" },
    Tab { name:"Crosshair", title:"Crosshair", group:"VISUALS", icon:"target" },
    Tab { name:"Radar", title:"Radar", group:"VISUALS", icon:"radar" },
    Tab { name:"Movement", title:"Movement", group:"WORLD / PLAYER", icon:"move" },
    Tab { name:"Player", title:"Player", group:"WORLD / PLAYER", icon:"person" },
    Tab { name:"Camera", title:"Camera", group:"WORLD / PLAYER", icon:"camera" },
    Tab { name:"World", title:"World", group:"WORLD / PLAYER", icon:"globe" },
    Tab { name:"Misc", title:"Utilities", group:"OTHER", icon:"grid" },
    Tab { name:"Lua", title:"Lua Modules", group:"OTHER", icon:"code" },
    Tab { name:"Performance", title:"Performance", group:"OTHER", icon:"sliders" },
    Tab { name:"Config", title:"Configurations", group:"OTHER", icon:"folder" },
    Tab { name:"Settings", title:"UI Settings", group:"OTHER", icon:"sliders" },
];

#[derive(Serialize, Deserialize, Clone)]
#[serde(default, deny_unknown_fields)]
struct UiPrefs {
    scale: f32,
    tab: usize,
}
impl Default for UiPrefs {
    fn default() -> Self { Self { scale: 1.0, tab: 0 } }
}
impl UiPrefs {
    fn checked(mut self) -> Self {
        self.scale = if self.scale.is_finite() { self.scale.clamp(0.8, 1.2) } else { 1.0 };
        self.tab = self.tab.min(TABS.len() - 1);
        self
    }
}

struct App {
    prefs: UiPrefs,
    dir: Option<PathBuf>,
    key: String,
    remember: bool,
    auth: Option<license::License>,
    pending: Option<Receiver<Result<license::License, String>>>,
    status: String,
    status_color: Color32,
    search: String,
    config_json: String,
    auto_verify: bool,
}

fn panel(fill: Color32) -> egui::Frame {
    egui::Frame::none().fill(fill).rounding(10.0)
        .stroke(Stroke::new(1.0, BORDER)).inner_margin(egui::Margin::same(16.0))
}

fn theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = BG;
    visuals.extreme_bg_color = PANEL;
    visuals.faint_bg_color = SIDEBAR;
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = ACCENT;
    visuals.widgets.inactive.bg_fill = PANEL;
    visuals.widgets.inactive.weak_bg_fill = PANEL;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(48, 34, 65);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(48, 34, 65);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.active.bg_fill = ACCENT;
    visuals.widgets.active.weak_bg_fill = ACCENT;
    ctx.set_visuals(visuals);
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(10.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 8.0);
    ctx.set_style(style);
}

fn gradient(p: &egui::Painter, rect: Rect, a: Color32, b: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), a);
    mesh.colored_vertex(rect.right_top(), b);
    mesh.colored_vertex(rect.right_bottom(), b);
    mesh.colored_vertex(rect.left_bottom(), a);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(Shape::mesh(mesh));
}

fn logo(p: &egui::Painter, center: Pos2, size: f32) {
    for i in 1..=5 {
        let r = size * (52.0 + i as f32 * 33.0) / 230.0 * 0.48;
        let alpha = (255.0 * (0.65 - i as f32 * 0.08)) as u8;
        let points = vec![
            center + Vec2::new(0.0, -r), center + Vec2::new(r, 0.0),
            center + Vec2::new(0.0, r), center + Vec2::new(-r, 0.0),
        ];
        p.add(Shape::closed_line(points, Stroke::new(1.0, Color32::from_rgba_unmultiplied(175,133,250,alpha))));
    }
    p.text(center, Align2::CENTER_CENTER, "B", FontId::proportional((size * 0.30).max(12.0)), TEXT);
}

fn nav_icon(p: &egui::Painter, center: Pos2, kind: &str) {
    let c = center;
    let s = Stroke::new(1.3, ACCENT);
    let point = |x, y| c + Vec2::new(x, y);
    let line = |x1,y1,x2,y2| { p.line_segment([point(x1,y1), point(x2,y2)],s); };
    match kind {
        "target" | "radar" => {
            p.circle_stroke(c, 6.0, s);
            p.circle_filled(c, 1.5, ACCENT);
            if kind == "target" {
                line(-8.0,0.0,-4.0,0.0); line(4.0,0.0,8.0,0.0);
                line(0.0,-8.0,0.0,-4.0); line(0.0,4.0,0.0,8.0);
            } else { line(0.0,0.0,6.0,-6.0); }
        }
        "eye" => {
            p.add(Shape::closed_line(vec![point(-8.0,0.0),point(0.0,-5.0),point(8.0,0.0),point(0.0,5.0)],s));
            p.circle_stroke(c,2.5,s);
        }
        "camera" => {
            p.rect_stroke(Rect::from_center_size(c,Vec2::new(15.0,10.0)),2.0,s);
            p.circle_stroke(c,3.0,s); line(-4.0,-7.0,1.0,-7.0);
        }
        "person" => {
            p.circle_stroke(point(0.0,-4.0),3.0,s);
            p.rect_stroke(Rect::from_center_size(point(0.0,4.0),Vec2::new(12.0,7.0)),3.0,s);
        }
        "globe" => {
            p.circle_stroke(c,7.0,s); line(-7.0,0.0,7.0,0.0); line(0.0,-7.0,0.0,7.0);
        }
        "move" => {
            line(-7.0,0.0,7.0,0.0); line(-7.0,0.0,-3.0,-4.0); line(-7.0,0.0,-3.0,4.0);
            line(7.0,0.0,3.0,-4.0); line(7.0,0.0,3.0,4.0);
        }
        "folder" => {
            p.rect_stroke(Rect::from_center_size(point(0.0,1.0),Vec2::new(15.0,10.0)),2.0,s);
            line(-6.0,-6.0,0.0,-6.0);
        }
        "code" => {
            line(-3.0,-5.0,-7.0,0.0); line(-7.0,0.0,-3.0,5.0);
            line(3.0,-5.0,7.0,0.0); line(7.0,0.0,3.0,5.0);
        }
        "grid" => {
            for x in [-4.0,4.0] { for y in [-4.0,4.0] {
                p.rect_stroke(Rect::from_center_size(point(x,y),Vec2::splat(5.0)),1.0,s);
            } }
        }
        _ => {
            for (y,x) in [(-5.0,-3.0),(0.0,3.0),(5.0,-1.0)] {
                line(-7.0,y,7.0,y);
                p.circle_filled(point(x,y),2.0,ACCENT);
            }
        }
    }
}

fn nav_button(ui: &mut egui::Ui, tab: Tab, selected: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), Sense::click());
    let p = ui.painter();
    if selected || response.hovered() {
        p.rect_filled(rect, 5.0, if selected { Color32::from_rgb(48,32,69) } else { PANEL });
    }
    if selected {
        p.rect_filled(Rect::from_min_size(rect.left_top(),Vec2::new(3.0,rect.height())),1.0,ACCENT);
    }
    nav_icon(p, Pos2::new(rect.left()+20.0,rect.center().y),tab.icon);
    p.text(Pos2::new(rect.left()+42.0,rect.center().y),Align2::LEFT_CENTER,tab.name,FontId::proportional(14.0),if selected { TEXT } else { MUTED });
    response.clicked()
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme(&cc.egui_ctx);
        let dir = license::data_dir();
        let status = dir.as_ref().err().cloned().unwrap_or_else(|| "Waiting for license verification...".into());
        let dir = dir.ok();
        let prefs = dir.as_ref().and_then(|d| std::fs::read_to_string(d.join("ui.json")).ok())
            .and_then(|s| serde_json::from_str::<UiPrefs>(&s).ok()).unwrap_or_default().checked();
        cc.egui_ctx.set_zoom_factor(prefs.scale);
        let remembered = dir.as_ref().and_then(|d| license::read_remembered(d));
        let auto_verify = remembered.is_some();
        Self { prefs, dir, key: remembered.unwrap_or_default(), remember:auto_verify, auth:None,
            pending:None, status, status_color:MUTED, search:String::new(), config_json:String::new(), auto_verify }
    }

    fn set_status(&mut self, message: impl Into<String>, color: Color32) {
        self.status = message.into();
        self.status_color = color;
    }

    fn verify(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() { return; }
        let Some(dir) = self.dir.clone() else {
            self.set_status("Local application storage is unavailable.",RED); return;
        };
        let key = self.key.trim().to_owned();
        if key.is_empty() || key.len()>512 {
            self.set_status("Enter a valid license key.",RED); return;
        }
        let (tx,rx) = mpsc::channel();
        let repaint = ctx.clone();
        self.pending = Some(rx);
        self.set_status("Checking license with API...",MUTED);
        std::thread::spawn(move || {
            let _ = tx.send(license::verify(&dir,&key));
            repaint.request_repaint();
        });
    }

    fn poll(&mut self) {
        let result = match self.pending.as_ref().map(Receiver::try_recv) {
            Some(Ok(result)) => result,
            Some(Err(TryRecvError::Disconnected)) => Err("License verification interrupted.".into()),
            _ => return,
        };
        self.pending = None;
        match result {
            Ok(valid) => {
                let key = if self.remember { Some(self.key.trim()) } else { None };
                let store = self.dir.as_ref().map(|dir| license::remember(dir,key));
                self.key.clear();
                self.auth = Some(valid);
                if let Some(Err(err)) = store { self.set_status(err,RED); }
                else { self.set_status("Access granted. Installation verified.",GREEN); }
            }
            Err(err) => self.set_status(err,RED),
        }
    }

    fn sign_out(&mut self) {
        self.auth = None;
        self.remember = false;
        self.key.clear();
        let result = self.dir.as_ref().map(|dir| license::remember(dir,None));
        if let Some(Err(err)) = result { self.set_status(err,RED); }
        else { self.set_status("Signed out. Enter a license to continue.",MUTED); }
    }

    fn save_prefs(&mut self) {
        let result = self.dir.as_ref().ok_or("Local storage unavailable.".to_string())
            .and_then(|dir| serde_json::to_string_pretty(&self.prefs).map_err(|e| e.to_string())
                .and_then(|data| std::fs::write(dir.join("ui.json"),data).map_err(|_| "Cannot save UI settings.".into())));
        match result {
            Ok(()) => self.set_status("UI settings saved.",GREEN),
            Err(err) => self.set_status(err,RED),
        }
    }

    fn license_screen(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().frame(egui::Frame::none().fill(BG)).show(ctx,|ui| {
            let width = 740.0_f32.min(ui.available_width()-24.0);
            ui.add_space(((ui.available_height()-410.0)/2.0).max(12.0));
            ui.vertical_centered(|ui| {
                ui.allocate_ui_with_layout(Vec2::new(width,410.0),Layout::top_down(Align::Min),|ui| {
                    panel(BG).show(ui,|ui| {
                        ui.horizontal_top(|ui| {
                            let artwork_width = 280.0_f32.min(width*0.36);
                            let (art,_) = ui.allocate_exact_size(Vec2::new(artwork_width,378.0),Sense::hover());
                            let p=ui.painter();
                            gradient(p,art,Color32::from_rgb(57,30,95),Color32::from_rgb(14,15,28));
                            logo(p,Pos2::new(art.center().x,art.top()+151.0),artwork_width*0.80);
                            p.text(art.left_top()+Vec2::new(18.0,260.0),Align2::LEFT_TOP,"BRAVOHACK",FontId::proportional(24.0),TEXT);
                            p.text(art.left_top()+Vec2::new(19.0,296.0),Align2::LEFT_TOP,"LICENSE ACCESS",FontId::proportional(12.0),HOVER);
                            p.text(art.left_top()+Vec2::new(19.0,338.0),Align2::LEFT_TOP,"Installation-bound verification",FontId::proportional(11.0),MUTED);
                            ui.add_space(12.0);
                            ui.vertical(|ui| {
                                ui.set_min_width((width-artwork_width-65.0).max(220.0));
                                ui.add_space(12.0);
                                ui.label(RichText::new("BRAVOHACK  /  ACCESS").size(12.0).color(ACCENT).strong());
                                ui.add_space(24.0);
                                ui.label(RichText::new("License Verification").size(25.0).strong());
                                ui.label(RichText::new("Enter your license key. New keys are linked to this installation.").size(14.0).color(MUTED));
                                ui.add_space(10.0);
                                ui.label(RichText::new("LICENSE KEY").size(10.0).color(MUTED));
                                let busy=self.pending.is_some();
                                let response=ui.add_enabled(!busy,egui::TextEdit::singleline(&mut self.key).password(true)
                                    .hint_text("Enter your BravoHack license key").desired_width(f32::INFINITY).char_limit(512));
                                let enter=response.lost_focus() && ui.input(|i|i.key_pressed(egui::Key::Enter));
                                let (rect,click)=ui.allocate_exact_size(Vec2::new(ui.available_width(),46.0),if busy {Sense::hover()}else{Sense::click()});
                                gradient(ui.painter(),rect,Color32::from_rgb(119,60,218),Color32::from_rgb(65,156,205));
                                ui.painter().text(rect.center(),Align2::CENTER_CENTER,if busy {"VERIFYING..."}else{"VERIFY & UNLOCK"},FontId::proportional(13.0),Color32::WHITE);
                                if !busy && (click.clicked() || enter) {self.verify(ctx);}
                                ui.horizontal(|ui| {
                                    let w=(ui.available_width()-10.0)/2.0;
                                    if ui.add_sized([w,34.0],egui::Button::new("Get Key")).clicked() {
                                        ctx.output_mut(|out|out.copied_text=license::API.to_owned());
                                        self.set_status("License API link copied. Contact your license provider for a key.",GREEN);
                                    }
                                    if ui.add_sized([w,34.0],egui::Button::new("Close")).clicked() {ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
                                });
                                if ui.add_enabled(!busy,egui::Checkbox::new(&mut self.remember,"Remember key on this installation")).changed() && !self.remember {
                                    let result=self.dir.as_ref().map(|d|license::remember(d,None));
                                    if let Some(Err(err))=result {self.set_status(err,RED);}
                                }
                                ui.label(RichText::new(&self.status).color(self.status_color).size(12.0));
                            });
                        });
                    });
                });
            });
        });
    }

    fn menu(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("brand").exact_height(58.0)
            .frame(egui::Frame::none().fill(SIDEBAR).inner_margin(egui::Margin::symmetric(20.0,8.0))).show(ctx,|ui| {
                ui.horizontal_centered(|ui| {
                    let (r,_)=ui.allocate_exact_size(Vec2::splat(36.0),Sense::hover());
                    logo(ui.painter(),r.center(),36.0);
                    ui.label(RichText::new("BRAVOHACK").size(21.0).strong());
                    ui.label(RichText::new("RUST").size(11.0).color(ACCENT).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center),|ui| {
                        if ui.button("CLOSE").clicked() {ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
                        ui.label(RichText::new("v0.1.0").color(MUTED));
                    });
                });
            });
        egui::TopBottomPanel::bottom("status").exact_height(30.0)
            .frame(egui::Frame::none().fill(SIDEBAR).inner_margin(egui::Margin::symmetric(14.0,4.0))).show(ctx,|ui| {
                ui.horizontal_centered(|ui| {
                    ui.label(RichText::new("UI ONLY").color(ACCENT).strong().size(11.0));
                    ui.label(RichText::new(&self.status).size(12.0).color(self.status_color));
                    ui.with_layout(Layout::right_to_left(Align::Center),|ui| {
                        if let Some(auth)=&self.auth {ui.label(RichText::new(auth.description()).color(GREEN).size(12.0));}
                    });
                });
            });
        egui::SidePanel::left("nav").exact_width(202.0).resizable(false)
            .frame(egui::Frame::none().fill(SIDEBAR).inner_margin(egui::Margin::same(12.0))).show(ctx,|ui| {
                egui::ScrollArea::vertical().show(ui,|ui| {
                    let mut group="";
                    for (i,tab) in TABS.iter().copied().enumerate() {
                        if tab.group!=group {
                            group=tab.group;
                            ui.add_space(8.0);
                            ui.label(RichText::new(group).size(10.0).color(MUTED).strong());
                        }
                        if nav_button(ui,tab,i==self.prefs.tab) {self.prefs.tab=i;self.search.clear();}
                    }
                });
            });
        egui::CentralPanel::default().frame(egui::Frame::none().fill(BG).inner_margin(egui::Margin::same(20.0))).show(ctx,|ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(TABS[self.prefs.tab].title).size(22.0).strong());
                    ui.label(RichText::new("Standalone interface").size(12.0).color(MUTED));
                });
                ui.with_layout(Layout::right_to_left(Align::Center),|ui| {
                    if ui.button("Clear").clicked(){self.search.clear();}
                    ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Search all tabs...").desired_width(220.0).char_limit(100));
                });
            });
            ui.separator();
            egui::ScrollArea::vertical().show(ui,|ui| {
                let query=self.search.trim().to_lowercase();
                if !query.is_empty() {
                    let mut count=0;
                    for (i,tab) in TABS.iter().copied().enumerate() {
                        if format!("{} {}",tab.name,tab.title).to_lowercase().contains(&query) {
                            count+=1;
                            if nav_button(ui,tab,false){self.prefs.tab=i;self.search.clear();}
                        }
                    }
                    if count==0 {ui.label(RichText::new("No matching tabs").color(MUTED));}
                } else {
                    match TABS[self.prefs.tab].name {
                        "Settings" => self.settings(ui,ctx),
                        "Config" => self.config(ui,ctx),
                        _ => {
                            panel(PANEL).show(ui,|ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(RichText::new("No features loaded").size(16.0).strong());
                                ui.label(RichText::new("This page is intentionally empty. Only the interface is installed.").color(MUTED));
                                ui.add_space(10.0);
                            });
                        }
                    }
                }
            });
        });
    }

    fn settings(&mut self,ui:&mut egui::Ui,ctx:&egui::Context) {
        panel(PANEL).show(ui,|ui| {
            ui.label(RichText::new("Interface").strong().color(ACCENT));
            if ui.add(egui::Slider::new(&mut self.prefs.scale,0.8..=1.2).text("UI scale")).changed() {
                ctx.set_zoom_factor(self.prefs.scale);
            }
            if ui.button("Reset UI settings").clicked() {
                self.prefs=UiPrefs::default(); ctx.set_zoom_factor(self.prefs.scale);
            }
            if ui.button("Save UI settings").clicked(){self.save_prefs();}
        });
        ui.add_space(10.0);
        panel(PANEL).show(ui,|ui| {
            ui.label(RichText::new("License").strong().color(ACCENT));
            if let Some(dir)=&self.dir {ui.label(RichText::new(dir.display().to_string()).color(MUTED).size(12.0));}
            if ui.button("Sign out / forget key").clicked(){self.sign_out();}
        });
    }

    fn config(&mut self,ui:&mut egui::Ui,ctx:&egui::Context) {
        panel(PANEL).show(ui,|ui| {
            ui.label(RichText::new("Import / Export").strong().color(ACCENT));
            ui.label(RichText::new("UI preferences only. No license or installation credentials.").color(MUTED));
            ui.add(egui::TextEdit::multiline(&mut self.config_json).desired_rows(7).desired_width(f32::INFINITY).char_limit(4096));
            ui.horizontal(|ui| {
                if ui.button("Export JSON").clicked() {
                    self.config_json=serde_json::to_string_pretty(&self.prefs).unwrap_or_default();
                    ctx.output_mut(|out|out.copied_text=self.config_json.clone());
                    self.set_status("UI settings exported.",GREEN);
                }
                if ui.button("Import JSON").clicked() {
                    match serde_json::from_str::<UiPrefs>(&self.config_json) {
                        Ok(prefs)=>{self.prefs=prefs.checked();ctx.set_zoom_factor(self.prefs.scale);self.set_status("UI settings imported.",GREEN);}
                        Err(_)=>self.set_status("Invalid UI settings JSON.",RED),
                    }
                }
                if ui.button("Save").clicked(){self.save_prefs();}
            });
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx:&egui::Context, _frame:&mut eframe::Frame) {
        if self.auto_verify {
            self.auto_verify=false;
            self.verify(ctx);
        }
        self.poll();
        if self.auth.as_ref().is_some_and(license::License::expired) {
            self.sign_out();
            self.set_status("License expired. Enter a new key.",RED);
        }
        if self.auth.is_some() {
            ctx.request_repaint_after(Duration::from_secs(1));
            self.menu(ctx);
        } else {
            self.license_screen(ctx);
        }
    }
}

fn main() -> eframe::Result<()> {
    let options=eframe::NativeOptions {
        viewport:egui::ViewportBuilder::default().with_inner_size([1120.0,660.0]).with_min_inner_size([960.0,600.0]),
        ..Default::default()
    };
    eframe::run_native("BRAVOHACK - Rust",options,Box::new(|cc|Box::new(App::new(cc))))
}
