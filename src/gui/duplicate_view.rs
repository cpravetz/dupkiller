use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc;
use crate::core::{DuplicateSet, FileInfo};
use crate::gui::app::UiAction;
use crate::utils::{format_file_size, get_file_icon, truncate_path};

pub struct DuplicateView;

impl DuplicateView {
    pub fn show_duplicate_sets(
        ui: &mut egui::Ui, 
        duplicate_sets: &[DuplicateSet],
        selected_file: &mut Option<FileInfo>,
        status_sender: Option<&mpsc::Sender<String>>,
        action_sender: Option<&mpsc::Sender<UiAction>>,
    ) {
        let row_height = ui.text_style_height(&egui::TextStyle::Body);
        let num_rows = duplicate_sets.len();

        egui::ScrollArea::vertical().show_rows(ui, row_height, num_rows, |ui, row_range| {
            for i in row_range {
                let set = &duplicate_sets[i];
                if set.files.is_empty() {
                    continue;
                }
                
                let total_size = set.files.len() as u64 * set.files[0].size;
                let wasted_size = (set.files.len() - 1) as u64 * set.files[0].size;
                
                let set_id = format!("{:?}", set.files[0].path);

                                ui.collapsing(
                    format!("Duplicate Set {} - {} files - {} total ({} wasted)", 
                           i + 1, 
                           set.files.len(), 
                           format_file_size(total_size),
                           format_file_size(wasted_size)
                    ),
                    |ui| {
                        Self::show_duplicate_set_actions(ui, set, action_sender);
                        ui.separator();
                        Self::show_duplicate_files(ui, set, selected_file, status_sender, action_sender);
                    }
                );
                
                ui.add_space(5.0);
            }
        });
    }
    
    fn show_duplicate_set_actions(ui: &mut egui::Ui, set: &DuplicateSet, action_sender: Option<&mpsc::Sender<UiAction>>) {
        ui.horizontal(|ui| {
            if ui.button("🗑️ Delete All But Newest").clicked() {
                if let Some(sender) = action_sender {
                    let paths: Vec<PathBuf> = set.files.iter().map(|f| f.path.clone()).collect();
                    sender.send(UiAction::PreserveNewest(paths)).unwrap();
                }
            }
            
            if ui.button("🗑️ Delete All But Oldest").clicked() {
                if let Some(sender) = action_sender {
                    let paths: Vec<PathBuf> = set.files.iter().map(|f| f.path.clone()).collect();
                    sender.send(UiAction::PreserveOldest(paths)).unwrap();
                }
            }
            
            if ui.button("📊 Compare Files").clicked() {
                // TODO: Implement file comparison view
            }
        });
    }
    
    fn show_duplicate_files(
        ui: &mut egui::Ui, 
        set: &DuplicateSet, 
        selected_file: &mut Option<FileInfo>,
        status_sender: Option<&mpsc::Sender<String>>,
        action_sender: Option<&mpsc::Sender<UiAction>>,
    ) {
        for file in &set.files {
            ui.horizontal(|ui| {
                // File icon
                ui.label(get_file_icon(&file.path));
                
                // File selection
                let is_selected = selected_file.as_ref()
                    .map_or(false, |f| f.path == file.path);
                
                if ui.selectable_label(
                    is_selected,
                    truncate_path(&file.path, 60)
                ).clicked() {
                    *selected_file = Some(file.clone());
                }
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Individual file actions
                    if ui.small_button("🗑️").on_hover_text("Delete this file").clicked() {
                        if let Some(sender) = action_sender {
                            sender.send(UiAction::DeleteFiles(vec![file.path.clone()])).unwrap();
                        }
                    }
                    
                    if ui.small_button("♻️").on_hover_text("Move to recycle bin").clicked() {
                        if let Some(sender) = action_sender {
                            sender.send(UiAction::RecycleFiles(vec![file.path.clone()])).unwrap();
                        }
                    }
                    
                    if ui.small_button("📂").on_hover_text("Show in explorer").clicked() {
                        Self::show_in_explorer(&file.path);
                    }

                    if ui.small_button("🗑️ F").on_hover_text("Delete all duplicates in this folder").clicked() {
                        if let Some(sender) = action_sender {
                            sender.send(UiAction::DeleteDuplicatesInFolder(file.path.clone())).unwrap();
                        }
                    }
                    
                    if ui.small_button("📋").on_hover_text("Copy path").clicked() {
                        ui.output_mut(|o| o.copied_text = file.path.to_string_lossy().to_string());
                    }
                    
                    // File size and date
                    ui.label(format_file_size(file.size));
                    
                    if let Ok(modified) = file.modified.duration_since(std::time::UNIX_EPOCH) {
                        let datetime = chrono::DateTime::from_timestamp(modified.as_secs() as i64, 0)
                            .unwrap_or_default();
                        ui.label(datetime.format("%Y-%m-%d").to_string());
                    }
                });
            });
        }
    }
    
    fn show_in_explorer(path: &std::path::Path) {
        #[cfg(target_os = "windows")]
        {
            let _ = std::process::Command::new("explorer")
                .args(["/select,", &path.to_string_lossy()])
                .spawn();
        }
        
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("open")
                .args(["-R", &path.to_string_lossy()])
                .spawn();
        }
        
        #[cfg(target_os = "linux")]
        {
            if let Some(parent) = path.parent() {
                let _ = std::process::Command::new("xdg-open")
                    .arg(parent)
                    .spawn();
            }
        }
    }
}