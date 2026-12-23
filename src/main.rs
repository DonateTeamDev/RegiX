
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![windows_subsystem = "windows"]

mod registry;

use eframe::egui;
use registry::{
    parse_hex_data,
    parse_integer,
    Hive,
    RegistryReader,
    RegistryValue,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ValueKind {
    String,
    ExpandString,
    Binary,
    Dword,
    Qword,
    MultiString,
}

impl ValueKind {
    const ALL: [ValueKind; 6] = [
        ValueKind::String,
        ValueKind::ExpandString,
        ValueKind::Binary,
        ValueKind::Dword,
        ValueKind::Qword,
        ValueKind::MultiString,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::String => "REG_SZ",
            Self::ExpandString => "REG_EXPAND_SZ",
            Self::Binary => "REG_BINARY",
            Self::Dword => "REG_DWORD",
            Self::Qword => "REG_QWORD",
            Self::MultiString => "REG_MULTI_SZ",
        }
    }

    fn from_registry(kind: &str) -> Self {
        match kind {
            "REG_EXPAND_SZ" => Self::ExpandString,
            "REG_BINARY" => Self::Binary,
            "REG_DWORD" => Self::Dword,
            "REG_QWORD" => Self::Qword,
            "REG_MULTI_SZ" => Self::MultiString,
            _ => Self::String,
        }
    }
}

struct RegiXApp {
    reader: RegistryReader,
    hive: Hive,
    path: String,

    entries: Vec<String>,
    values: Vec<RegistryValue>,

    selected_subkey: Option<String>,
    selected_value: Option<String>,

    status: String,
	show_about: bool,
	favorites: Vec<(Hive, String)>,

    show_create_key: bool,
    new_key_name: String,

    show_rename_key: bool,
    rename_key_name: String,

    show_delete_key: bool,
    delete_key_name: String,

    show_value_editor: bool,
    editing_value: bool,
    value_name: String,
    value_data: String,
    value_kind: ValueKind,

    show_rename_value: bool,
    rename_value_name: String,

    show_delete_value: bool,
    delete_value_name: String,
}

impl RegiXApp {
    fn new() -> Self {
        let mut app = Self {
            reader: RegistryReader,
            hive: Hive::CurrentUser,
            path: String::new(),

            entries: Vec::new(),
            values: Vec::new(),

            selected_subkey: None,
            selected_value: None,

            status: "Ready".into(),
			show_about: false,
			favorites: Vec::new(),

            show_create_key: false,
            new_key_name: String::new(),

            show_rename_key: false,
            rename_key_name: String::new(),

            show_delete_key: false,
            delete_key_name: String::new(),

            show_value_editor: false,
            editing_value: false,
            value_name: String::new(),
            value_data: String::new(),
            value_kind: ValueKind::String,

            show_rename_value: false,
            rename_value_name: String::new(),

            show_delete_value: false,
            delete_value_name: String::new(),
        };

        app.reload();
        app
    }

    fn reload(&mut self) {
        self.selected_subkey = None;
        self.selected_value = None;

        self.entries = match self.reader.subkeys(self.hive, &self.path) {
            Ok(items) => items,
            Err(err) => {
                self.values.clear();
                self.status = err;
                return;
            }
        };

        self.values = match self.reader.values(self.hive, &self.path) {
            Ok(items) => items,
            Err(err) => {
                self.status = err;
                Vec::new()
            }
        };

        self.status = format!(
            "{} subkeys · {} values",
            self.entries.len(),
            self.values.len()
        );
    }

    fn refresh_values(&mut self) {
        self.values = match self.reader.values(self.hive, &self.path) {
            Ok(items) => items,
            Err(err) => {
                self.status = err;
                Vec::new()
            }
        };
    }

    fn create_key(&mut self) {
        match self.reader.create_subkey(
            self.hive,
            &self.path,
            &self.new_key_name,
        ) {
            Ok(()) => {
                self.status = format!(
                    "Subkey '{}' created.",
                    self.new_key_name.trim()
                );

                self.new_key_name.clear();
                self.show_create_key = false;
                self.reload();
            }

            Err(err) => {
                self.status = format!("Create key failed: {err}");
            }
        }
    }

    fn rename_key(&mut self) {
        let Some(old_name) = self.selected_subkey.clone() else {
            return;
        };

        match self.reader.rename_subkey(
            self.hive,
            &self.path,
            &old_name,
            &self.rename_key_name,
        ) {
            Ok(()) => {
                self.status = format!(
                    "Subkey '{}' renamed to '{}'.",
                    old_name,
                    self.rename_key_name
                );

                self.show_rename_key = false;
                self.rename_key_name.clear();
                self.reload();
            }

            Err(err) => {
                self.status = format!("Rename key failed: {err}");
            }
        }
    }

    fn delete_key(&mut self) {
        match self.reader.delete_subkey(
            self.hive,
            &self.path,
            &self.delete_key_name,
        ) {
            Ok(()) => {
                self.status = format!(
                    "Subkey '{}' deleted.",
                    self.delete_key_name
                );

                self.show_delete_key = false;
                self.delete_key_name.clear();
                self.reload();
            }

            Err(err) => {
                self.status = format!("Delete key failed: {err}");
                self.show_delete_key = false;
            }
        }
    }

    fn open_key(&mut self, name: &str) {
        self.path = if self.path.is_empty() {
            name.to_string()
        } else {
            format!("{}\\{}", self.path, name)
        };

        self.reload();
    }

    fn navigate_up(&mut self) {
        if let Some((parent, _)) = self.path.rsplit_once('\\') {
            self.path = parent.to_string();
        } else {
            self.path.clear();
        }

        self.reload();
    }

    fn load_selected_subkey_values(&mut self, name: &str) {
        let full_path = if self.path.is_empty() {
            name.to_string()
        } else {
            format!("{}\\{}", self.path, name)
        };

        self.values = match self.reader.values(self.hive, &full_path) {
            Ok(values) => values,
            Err(err) => {
                self.status = err;
                Vec::new()
            }
        };

        self.selected_subkey = Some(name.to_string());
        self.selected_value = None;
    }

    fn open_new_value_dialog(&mut self) {
        self.editing_value = false;
        self.value_name.clear();
        self.value_data.clear();
        self.value_kind = ValueKind::String;
        self.show_value_editor = true;
    }

    fn open_edit_value_dialog(&mut self, value: &RegistryValue) {
        self.editing_value = true;
        self.value_name = value.name.clone();
        self.value_kind = ValueKind::from_registry(&value.kind);

        self.value_data = match self.value_kind {
            ValueKind::String | ValueKind::ExpandString => {
                value.data.clone()
            }

            ValueKind::Binary => value.data.clone(),

            ValueKind::Dword => {
                if value.raw_data.len() >= 4 {
                    let number = u32::from_le_bytes(
                        value.raw_data[0..4].try_into().unwrap()
                    );
                    format!("0x{number:08X}")
                } else {
                    "0".into()
                }
            }

            ValueKind::Qword => {
                if value.raw_data.len() >= 8 {
                    let number = u64::from_le_bytes(
                        value.raw_data[0..8].try_into().unwrap()
                    );
                    format!("0x{number:016X}")
                } else {
                    "0".into()
                }
            }

            ValueKind::MultiString => {
                let words: Vec<u16> = value.raw_data
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .collect();

                String::from_utf16_lossy(&words)
                    .trim_matches('\0')
                    .replace('\0', "\n")
            }
        };

        self.show_value_editor = true;
    }

    fn save_value(&mut self) {
        let result = match self.value_kind {
            ValueKind::String => {
                self.reader.set_string(
                    self.hive,
                    &self.path,
                    &self.value_name,
                    &self.value_data,
                )
            }

            ValueKind::ExpandString => {
                self.reader.set_expand_string(
                    self.hive,
                    &self.path,
                    &self.value_name,
                    &self.value_data,
                )
            }

            ValueKind::Binary => {
                match parse_hex_data(&self.value_data) {
                    Ok(bytes) => self.reader.set_binary(
                        self.hive,
                        &self.path,
                        &self.value_name,
                        &bytes,
                    ),
                    Err(err) => Err(err),
                }
            }

            ValueKind::Dword => {
                match parse_integer(&self.value_data) {
                    Ok(number) if number <= u32::MAX as u64 => {
                        self.reader.set_dword(
                            self.hive,
                            &self.path,
                            &self.value_name,
                            number as u32,
                        )
                    }
                    Ok(_) => Err("DWORD must not exceed 0xFFFFFFFF.".into()),
                    Err(err) => Err(err),
                }
            }

            ValueKind::Qword => {
                match parse_integer(&self.value_data) {
                    Ok(number) => self.reader.set_qword(
                        self.hive,
                        &self.path,
                        &self.value_name,
                        number,
                    ),
                    Err(err) => Err(err),
                }
            }

            ValueKind::MultiString => {
                let items: Vec<String> = self.value_data
                    .lines()
                    .map(str::to_string)
                    .collect();

                self.reader.set_multi_string(
                    self.hive,
                    &self.path,
                    &self.value_name,
                    &items,
                )
            }
        };

        match result {
            Ok(()) => {
                self.status = if self.editing_value {
                    format!("Value '{}' updated.", self.value_name)
                } else {
                    format!("Value '{}' created.", self.value_name)
                };

                self.show_value_editor = false;
                self.refresh_values();
            }

            Err(err) => {
                self.status = format!("Save value failed: {err}");
            }
        }
    }

    fn rename_value(&mut self) {
        let Some(old_name) = self.selected_value.clone() else {
            return;
        };

        match self.reader.rename_value(
            self.hive,
            &self.path,
            &old_name,
            &self.rename_value_name,
        ) {
            Ok(()) => {
                self.status = format!(
                    "Value '{}' renamed to '{}'.",
                    old_name,
                    self.rename_value_name
                );

                self.show_rename_value = false;
                self.rename_value_name.clear();
                self.refresh_values();
                self.selected_value = None;
            }

            Err(err) => {
                self.status = format!("Rename value failed: {err}");
            }
        }
    }

    fn delete_value(&mut self) {
        match self.reader.delete_value(
            self.hive,
            &self.path,
            &self.delete_value_name,
        ) {
            Ok(()) => {
                self.status = format!(
                    "Value '{}' deleted.",
                    self.delete_value_name
                );

                self.show_delete_value = false;
                self.delete_value_name.clear();
                self.refresh_values();
                self.selected_value = None;
            }

            Err(err) => {
                self.status = format!("Delete value failed: {err}");
                self.show_delete_value = false;
            }
        }
    }

    fn show_create_key_window(&mut self, ctx: &egui::Context) {
        if !self.show_create_key {
            return;
        }

        let mut open = self.show_create_key;
        let mut create_clicked = false;
        let mut cancel_clicked = false;

        egui::Window::new("Create new subkey")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("Parent key:");
                ui.monospace(format!(
                    "{}\\{}",
                    self.hive.label(),
                    self.path
                ));

                ui.separator();
                ui.label("Subkey name:");

                ui.text_edit_singleline(&mut self.new_key_name);

                ui.horizontal(|ui| {
                    if ui.button("Create").clicked() {
                        create_clicked = true;
                    }

                    if ui.button("Cancel").clicked() {
                        cancel_clicked = true;
                    }
                });
            });

        self.show_create_key = open && !cancel_clicked;

        if create_clicked {
            self.create_key();
        }
    }

    fn show_rename_key_window(&mut self, ctx: &egui::Context) {
        if !self.show_rename_key {
            return;
        }

        let mut open = self.show_rename_key;
        let mut rename_clicked = false;
        let mut cancel_clicked = false;

        egui::Window::new("Rename subkey")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("New name:");
                ui.text_edit_singleline(&mut self.rename_key_name);

                ui.horizontal(|ui| {
                    if ui.button("Rename").clicked() {
                        rename_clicked = true;
                    }

                    if ui.button("Cancel").clicked() {
                        cancel_clicked = true;
                    }
                });
            });

        self.show_rename_key = open && !cancel_clicked;

        if rename_clicked {
            self.rename_key();
        }
    }

    fn show_delete_key_window(&mut self, ctx: &egui::Context) {
        if !self.show_delete_key {
            return;
        }

        let mut open = self.show_delete_key;
        let mut delete_clicked = false;
        let mut cancel_clicked = false;

        egui::Window::new("Delete subkey?")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(format!(
                    "Delete subkey '{}'?",
                    self.delete_key_name
                ));

                ui.label(
                    "Only an empty subkey can be deleted.",
                );

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    if ui.button("Delete").clicked() {
                        delete_clicked = true;
                    }

                    if ui.button("Cancel").clicked() {
                        cancel_clicked = true;
                    }
                });
            });

        self.show_delete_key = open && !cancel_clicked;

        if delete_clicked {
            self.delete_key();
        }
    }

    fn show_value_editor_window(&mut self, ctx: &egui::Context) {
        if !self.show_value_editor {
            return;
        }

        let mut open = self.show_value_editor;
        let mut save_clicked = false;
        let mut cancel_clicked = false;

        let title = if self.editing_value {
            "Edit registry value"
        } else {
            "Create registry value"
        };

        egui::Window::new(title)
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(430.0)
            .show(ctx, |ui| {
                ui.label("Name:");

                ui.add(
                    egui::TextEdit::singleline(&mut self.value_name)
                        .desired_width(f32::INFINITY)
                        .hint_text("Empty = (Default)"),
                );

                ui.add_space(8.0);

                ui.label("Type:");

                egui::ComboBox::from_id_salt("value_kind_picker")
                    .selected_text(self.value_kind.label())
                    .show_ui(ui, |ui| {
                        for kind in ValueKind::ALL {
                            ui.selectable_value(
                                &mut self.value_kind,
                                kind,
                                kind.label(),
                            );
                        }
                    });

                ui.add_space(8.0);

                ui.label(match self.value_kind {
                    ValueKind::Binary => "Data (hexadecimal):",
                    ValueKind::Dword | ValueKind::Qword => {
                        "Data (decimal or 0x hexadecimal):"
                    }
                    ValueKind::MultiString => {
                        "Data (one string per line):"
                    }
                    _ => "Data:",
                });

                let rows = if self.value_kind == ValueKind::MultiString {
                    7
                } else {
                    4
                };

                ui.add(
                    egui::TextEdit::multiline(&mut self.value_data)
                        .desired_width(f32::INFINITY)
                        .desired_rows(rows),
                );

                if self.value_kind == ValueKind::Binary {
                    ui.weak("Example: 48 65 6C 6C 6F");
                }

                if self.value_kind == ValueKind::MultiString {
                    ui.weak("Each line becomes a separate string.");
                }

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        save_clicked = true;
                    }

                    if ui.button("Cancel").clicked() {
                        cancel_clicked = true;
                    }
                });
            });

        self.show_value_editor = open && !cancel_clicked;

        if save_clicked {
            self.save_value();
        }
    }

    fn show_rename_value_window(&mut self, ctx: &egui::Context) {
        if !self.show_rename_value {
            return;
        }

        let mut open = self.show_rename_value;
        let mut rename_clicked = false;
        let mut cancel_clicked = false;

        egui::Window::new("Rename value")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label("New value name:");
                ui.text_edit_singleline(&mut self.rename_value_name);

                ui.horizontal(|ui| {
                    if ui.button("Rename").clicked() {
                        rename_clicked = true;
                    }

                    if ui.button("Cancel").clicked() {
                        cancel_clicked = true;
                    }
                });
            });

        self.show_rename_value = open && !cancel_clicked;

        if rename_clicked {
            self.rename_value();
        }
    }

    fn show_delete_value_window(&mut self, ctx: &egui::Context) {
        if !self.show_delete_value {
            return;
        }

        let mut open = self.show_delete_value;
        let mut delete_clicked = false;
        let mut cancel_clicked = false;

        egui::Window::new("Delete value?")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                let display_name = if self.delete_value_name.is_empty() {
                    "(Default)"
                } else {
                    &self.delete_value_name
                };

                ui.label(format!("Delete value '{display_name}'?"));

                ui.horizontal(|ui| {
                    if ui.button("Delete").clicked() {
                        delete_clicked = true;
                    }

                    if ui.button("Cancel").clicked() {
                        cancel_clicked = true;
                    }
                });
            });

        self.show_delete_value = open && !cancel_clicked;

        if delete_clicked {
            self.delete_value();
        }
    }
}

impl eframe::App for RegiXApp {
    fn update(
        &mut self,
        ctx: &egui::Context,
        _frame: &mut eframe::Frame,
    ) {
		// Main menu.
        egui::TopBottomPanel::top("main_menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {

                // FILE
                ui.menu_button("File", |ui| {
                    ui.add_enabled(false, egui::Button::new("Import .reg"));

                    ui.add_enabled(false, egui::Button::new("Export .reg"));

                    ui.separator();

                    if ui.button("Exit").clicked() {
                        ctx.send_viewport_cmd(
                            egui::ViewportCommand::Close
                        );
                    }
                });

                // EDIT
                ui.menu_button("Edit", |ui| {
                    if ui.button("Copy current path").clicked() {
                        ctx.copy_text(format!(
                            "{}\\{}",
                            self.hive.label(),
                            self.path
                        ));

                        self.status = "Path copied.".into();
                        ui.close_menu();
                    }

                    let has_value = self.selected_value.is_some();

                    if ui.add_enabled(
                        has_value,
                        egui::Button::new("Copy selected value name")
                    ).clicked() {
                        if let Some(name) = &self.selected_value {
                            ctx.copy_text(if name.is_empty() {
                                "(Default)".into()
                            } else {
                                name.clone()
                            });
                        }

                        ui.close_menu();
                    }

                    ui.separator();

                    if ui.button("Refresh").clicked() {
                        self.reload();
                        ui.close_menu();
                    }
                });

                // VIEW
                ui.menu_button("View", |ui| {
                    if ui.button("Refresh").clicked() {
                        self.reload();
                        ui.close_menu();
                    }

                    if ui.button("Go up").clicked() {
                        self.navigate_up();
                        ui.close_menu();
                    }
                });

                // FAVORITES
                ui.menu_button("Favorites", |ui| {
                    if ui.button("Add current key").clicked() {
                        let favorite = (self.hive, self.path.clone());

                        if !self.favorites.contains(&favorite) {
                            self.favorites.push(favorite);
                            self.status = "Added to favorites.".into();
                        } else {
                            self.status = "Already in favorites.".into();
                        }

                        ui.close_menu();
                    }

                    if ui.button("Remove current key").clicked() {
                        self.favorites.retain(|(hive, path)| {
                            *hive != self.hive || path != &self.path
                        });

                        self.status = "Favorite removed.".into();
                        ui.close_menu();
                    }

                    ui.separator();

                    let favorites = self.favorites.clone();

                    if favorites.is_empty() {
                        ui.label("No favorites yet.");
                    }

                    for (hive, path) in favorites {
                        let label = if path.is_empty() {
                            hive.label().to_string()
                        } else {
                            format!("{}\\{}", hive.label(), path)
                        };

                        if ui.button(label).clicked() {
                            self.hive = hive;
                            self.path = path;
                            self.reload();
                            ui.close_menu();
                        }
                    }
                });

                // TOOLS
                ui.menu_button("Tools", |ui| {
                    if ui.button("Create new subkey").clicked() {
                        self.new_key_name.clear();
                        self.show_create_key = true;
                        ui.close_menu();
                    }

                    if ui.button("Create new value").clicked() {
                        self.open_new_value_dialog();
                        ui.close_menu();
                    }

                    ui.separator();

                    ui.add_enabled(
                        false,
                        egui::Button::new("Permissions")
                    );

                    ui.add_enabled(
                        false,
                        egui::Button::new("Options")
                    );
                });

                // HELP
                ui.menu_button("Help", |ui| {
                    if ui.button("About RegiX").clicked() {
                        self.show_about = true;
                        ui.close_menu();
                    }

                    ui.add_enabled(
                        false,
                        egui::Button::new("Documentation")
                    );
                });
            });
        });
		
        // Верхняя панель инструментов.
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("RegiX");
                ui.separator();

                let old_hive = self.hive;

                egui::ComboBox::from_id_salt("hive_picker")
                    .selected_text(self.hive.label())
                    .show_ui(ui, |ui| {
                        for hive in Hive::ALL {
                            ui.selectable_value(
                                &mut self.hive,
                                hive,
                                hive.label(),
                            );
                        }
                    });

                if old_hive != self.hive {
                    self.path.clear();
                    self.reload();
                }

                if ui.button("↑ Up").clicked() {
                    self.navigate_up();
                }

                if ui.button("↻ Refresh").clicked() {
                    self.reload();
                }

                if ui.button("+ New Key").clicked() {
                    self.new_key_name.clear();
                    self.show_create_key = true;
                }

                if ui.button("+ New Value").clicked() {
                    self.open_new_value_dialog();
                }
            });

            ui.horizontal(|ui| {
                ui.label("Path:");

                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.path)
                        .desired_width(f32::INFINITY),
                );

                if response.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    self.reload();
                }

                if ui.button("Go").clicked() {
                    self.reload();
                }
            });
        });

        // Нижняя панель статуса.
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
            });
        });

        // Левая панель: подразделы.
        egui::SidePanel::left("subkeys_panel")
            .resizable(true)
            .default_width(280.0)
            .min_width(180.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Subkeys");
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            if ui.small_button("+").clicked() {
                                self.new_key_name.clear();
                                self.show_create_key = true;
                            }
                        },
                    );
                });

                ui.separator();

                let mut open_key: Option<String> = None;
                let mut rename_key: Option<String> = None;
                let mut delete_key: Option<String> = None;
                let mut copy_key: Option<String> = None;

                egui::ScrollArea::vertical()
                    .id_salt("subkeys_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let subkeys = self.entries.clone();
						for subkey in subkeys {
                            let selected =
                                self.selected_subkey.as_deref()
                                    == Some(subkey.as_str());

                            let response =
                                ui.selectable_label(selected, &subkey);

                            if response.clicked() {
                                self.load_selected_subkey_values(&subkey);
                            }

                            if response.double_clicked() {
                                open_key = Some(subkey.clone());
                            }

                            response.context_menu(|ui| {
                                if ui.button("Open").clicked() {
                                    open_key = Some(subkey.clone());
                                    ui.close_menu();
                                }

                                if ui.button("Rename").clicked() {
                                    self.selected_subkey =
                                        Some(subkey.clone());

                                    rename_key = Some(subkey.clone());
                                    ui.close_menu();
                                }

                                if ui.button("Delete").clicked() {
                                    delete_key = Some(subkey.clone());
                                    ui.close_menu();
                                }

                                ui.separator();

                                if ui.button("Copy name").clicked() {
                                    copy_key = Some(subkey.clone());
                                    ui.close_menu();
                                }

                                if ui.button("Copy full path").clicked() {
                                    copy_key = Some(
                                        if self.path.is_empty() {
                                            format!(
                                                "{}\\{}",
                                                self.hive.label(),
                                                subkey
                                            )
                                        } else {
                                            format!(
                                                "{}\\{}\\{}",
                                                self.hive.label(),
                                                self.path,
                                                subkey
                                            )
                                        }
                                    );
                                    ui.close_menu();
                                }
                            });
                        }

                        // Контекстное меню пустого пространства.
                        let empty_response = ui.allocate_response(
                            ui.available_size(),
                            egui::Sense::click(),
                        );

                        empty_response.context_menu(|ui| {
                            if ui.button("New subkey").clicked() {
                                self.new_key_name.clear();
                                self.show_create_key = true;
                                ui.close_menu();
                            }

                            if ui.button("Refresh").clicked() {
                                self.reload();
                                ui.close_menu();
                            }

                            if ui.button("Copy current path").clicked() {
                                copy_key = Some(format!(
                                    "{}\\{}",
                                    self.hive.label(),
                                    self.path
                                ));
                                ui.close_menu();
                            }
                        });
                    });

                if let Some(name) = open_key {
                    self.open_key(&name);
                }

                if let Some(name) = rename_key {
                    self.rename_key_name = name;
                    self.show_rename_key = true;
                }

                if let Some(name) = delete_key {
                    self.delete_key_name = name;
                    self.show_delete_key = true;
                }

                if let Some(text) = copy_key {
                    ctx.copy_text(text);
                    self.status = "Copied to clipboard.".into();
                }
            });

        // Правая панель: параметры.
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Current key:");
                ui.monospace(format!(
                    "{}\\{}",
                    self.hive.label(),
                    self.path
                ));
            });

            ui.separator();

            ui.horizontal(|ui| {
                ui.strong("Values");

                if ui.small_button("+ New Value").clicked() {
                    self.open_new_value_dialog();
                }
            });

            ui.separator();

            let mut edit_value: Option<RegistryValue> = None;
            let mut rename_value: Option<String> = None;
            let mut delete_value: Option<String> = None;
            let mut copy_value: Option<String> = None;

            if self.values.is_empty() {
                ui.label("No values in this key.");

                let response = ui.allocate_response(
                    ui.available_size(),
                    egui::Sense::click(),
                );

                response.context_menu(|ui| {
                    if ui.button("New value").clicked() {
                        self.open_new_value_dialog();
                        ui.close_menu();
                    }

                    if ui.button("Refresh").clicked() {
                        self.refresh_values();
                        ui.close_menu();
                    }
                });
            } else {
                egui::ScrollArea::both().show(ui, |ui| {
                    egui::Grid::new("registry_values")
                        .striped(true)
                        .min_col_width(100.0)
                        .show(ui, |ui| {
                            ui.strong("Name");
                            ui.strong("Type");
                            ui.strong("Data");
                            ui.end_row();

                            for value in &self.values {
                                let display_name = if value.name.is_empty() {
                                    "(Default)"
                                } else {
                                    &value.name
                                };

                                let selected =
                                    self.selected_value.as_deref()
                                        == Some(value.name.as_str());

                                let response = ui.selectable_label(
                                    selected,
                                    display_name,
                                );

                                if response.clicked() {
                                    self.selected_value =
                                        Some(value.name.clone());
                                }

                                if response.double_clicked() {
                                    edit_value = Some(value.clone());
                                }

                                response.context_menu(|ui| {
                                    if ui.button("Modify").clicked() {
                                        edit_value = Some(value.clone());
                                        ui.close_menu();
                                    }

                                    if ui.button("Rename").clicked() {
                                        rename_value =
                                            Some(value.name.clone());
                                        ui.close_menu();
                                    }

                                    if ui.button("Delete").clicked() {
                                        delete_value =
                                            Some(value.name.clone());
                                        ui.close_menu();
                                    }

                                    ui.separator();

                                    if ui.button("Copy name").clicked() {
                                        copy_value =
                                            Some(value.name.clone());
                                        ui.close_menu();
                                    }

                                    if ui.button("Copy data").clicked() {
                                        copy_value =
                                            Some(value.data.clone());
                                        ui.close_menu();
                                    }
                                });

                                ui.label(&value.kind);
                                ui.label(&value.data);
                                ui.end_row();
                            }
                        });
                });

                // Контекстное меню области таблицы.
                let response = ui.allocate_response(
                    ui.available_size(),
                    egui::Sense::click(),
                );

                response.context_menu(|ui| {
                    if ui.button("New value").clicked() {
                        self.open_new_value_dialog();
                        ui.close_menu();
                    }

                    if ui.button("Refresh").clicked() {
                        self.refresh_values();
                        ui.close_menu();
                    }
                });
            }

            if let Some(value) = edit_value {
                self.open_edit_value_dialog(&value);
            }

            if let Some(name) = rename_value {
                self.selected_value = Some(name.clone());
                self.rename_value_name = name;
                self.show_rename_value = true;
            }

            if let Some(name) = delete_value {
                self.delete_value_name = name;
                self.show_delete_value = true;
            }

            if let Some(text) = copy_value {
                ctx.copy_text(text);
                self.status = "Copied to clipboard.".into();
            }
        });

        // Диалоговые окна.
        self.show_create_key_window(ctx);
        self.show_rename_key_window(ctx);
        self.show_delete_key_window(ctx);
        self.show_value_editor_window(ctx);
        self.show_rename_value_window(ctx);
        self.show_delete_value_window(ctx);
        // About RegiX window.
        if self.show_about {
            let mut open = self.show_about;

            egui::Window::new("About RegiX")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(300.0)
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.heading("RegiX");
                        ui.label("Windows Registry Editor");
                        ui.add_space(8.0);

                        ui.label("Version 0.1.0");
                        ui.label("Debug Preview");

                        ui.add_space(12.0);

                        ui.label("Written in Rust");
                        ui.label("Powered by egui");

                        ui.add_space(12.0);

                        ui.weak(
                            "This is an early development build."
                        );
                    });
                });

            self.show_about = open;
        }
	}
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 680.0])
            .with_min_inner_size([760.0, 480.0])
            .with_title("RegiX"),
        ..Default::default()
    };

    eframe::run_native(
        "RegiX",
        options,
        Box::new(|_cc| Ok(Box::new(RegiXApp::new()))),
    )
}
