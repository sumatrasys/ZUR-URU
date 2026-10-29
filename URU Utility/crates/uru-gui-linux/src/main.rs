// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u
// URU Archiving Suite - Native Linux Desktop GUI

use std::path::{Path, PathBuf};
use std::rc::Rc;
use slint::{ComponentHandle, ModelRc, VecModel};
use uru_app_state::AppController;

slint::include_modules!();

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = AppWindow::new()?;
    let controller = AppController::new();

    // 1. Initial Hardware Telemetry
    let hw = controller.get_hardware_status();
    app.set_simd_badge_text(hw.simd_badge.into());
    app.set_ram_badge_text(hw.ram_governor_badge.into());

    // 2. Helper to refresh the UI table and folders
    let refresh_view = {
        let app_weak = app.as_weak();
        let controller = controller.clone();
        move || {
            let app = match app_weak.upgrade() {
                Some(a) => a,
                None => return,
            };

            let current_dir = controller.get_current_dir();
            let current_archive = controller.get_current_archive_path().unwrap_or_default();

            let archive_filename = if !current_archive.is_empty() {
                Path::new(&current_archive)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&current_archive)
                    .to_string()
            } else {
                "No archive opened".to_string()
            };

            app.set_current_archive_name(archive_filename.into());
            let display_path = if current_dir.is_empty() {
                "/".to_string()
            } else {
                format!("/{}", current_dir)
            };
            app.set_current_path_display(display_path.into());

            // Populate entries
            let raw_entries = controller.get_entries_in_current_dir();
            let table_model = Rc::new(VecModel::default());

            for e in raw_entries {
                table_model.push(TableItem {
                    name: e.name.into(),
                    path: e.path.into(),
                    is_dir: e.is_dir,
                    size_str: e.size_str.into(),
                    packed_str: e.packed_str.into(),
                    ratio_str: e.ratio_str.into(),
                    format_name: e.format_name.into(),
                    risk_level: e.risk_level.into(),
                    is_cloaked: e.is_cloaked,
                });
            }
            app.set_entries(ModelRc::from(table_model));

            // Populate folder tree
            let raw_folders = controller.get_folder_tree();
            let folder_model = Rc::new(VecModel::default());
            for f in raw_folders {
                folder_model.push(FolderItem {
                    name: f.name.into(),
                    path: f.path.into(),
                    depth: f.depth as i32,
                });
            }
            app.set_folders(ModelRc::from(folder_model));

            // Populate status summary
            let (count, uncomp, comp, ratio) = controller.get_status_summary();
            app.set_status_items(format!("{} Items", count).into());
            app.set_status_size(format!("Size: {}", uncomp).into());
            app.set_status_packed(format!("Packed: {}", comp).into());
            app.set_status_ratio(format!("Ratio: {}", ratio).into());

            // Build Info Modal Text
            let info = format!(
                "Archive: {}\nPath: {}\nTotal Entries: {}\nUncompressed Volume: {}\nCompressed Volume: {}\nAverage Space Savings: {}\nIntegrity Engine: Ed25519 Merkle Root + BLAKE3\nPlatform: Linux (Wayland / X11 Native)",
                if !current_archive.is_empty() { Path::new(&current_archive).file_name().and_then(|n| n.to_str()).unwrap_or("Archive") } else { "None" },
                current_archive,
                count,
                uncomp,
                comp,
                ratio
            );
            app.set_info_text(info.into());
        }
    };

    // 3. Command-line file argument support (e.g. `uru-gui dataset.zur` or file-manager "Open With")
    if let Some(arg) = std::env::args().nth(1) {
        let p = PathBuf::from(arg);
        if p.exists() {
            if let Ok(()) = controller.open_archive(&p) {
                app.set_status_message("Archive opened successfully".into());
                refresh_view();
            }
        }
    }

    // 4. Connect Callbacks
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        let app_weak = app.as_weak();
        app.on_open_archive_dialog(move || {
            let file = rfd::FileDialog::new()
                .set_title("Open Archive - URU")
                .add_filter(
                    "All Supported Archives",
                    &["zur", "zip", "tar", "gz", "tgz", "zst", "tzst", "7z", "rar", "exe"],
                )
                .add_filter("Next-Gen ZUR Container (*.zur)", &["zur"])
                .add_filter("Standard ZIP (*.zip)", &["zip"])
                .add_filter("Tarball (*.tar, *.tar.gz, *.tar.zst)", &["tar", "gz", "zst"])
                .add_filter("7-Zip Archive (*.7z)", &["7z"])
                .pick_file();

            if let Some(path) = file {
                if let Some(app) = app_weak.upgrade() {
                    match controller.open_archive(&path) {
                        Ok(()) => {
                            app.set_status_message(format!("Loaded: {}", path.display()).into());
                            refresh();
                        }
                        Err(e) => {
                            app.set_status_message(format!("Error: {}", e).into());
                        }
                    }
                }
            }
        });
    }

    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_extract_dialog(move || {
            let folder = rfd::FileDialog::new()
                .set_title("Select Destination Folder for Extraction")
                .pick_folder();

            if let Some(dest) = folder {
                if let Some(app) = app_weak.upgrade() {
                    app.set_status_message("Extracting files...".into());
                    match controller.extract_all(&dest, None) {
                        Ok(()) => {
                            app.set_status_message(format!("Extracted to: {}", dest.display()).into());
                        }
                        Err(e) => {
                            app.set_status_message(format!("Extraction error: {}", e).into());
                        }
                    }
                }
            }
        });
    }

    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_test_archive(move || {
            if let Some(app) = app_weak.upgrade() {
                app.set_status_message("Verifying archive integrity...".into());
                match controller.test_archive(None) {
                    Ok(msg) => {
                        app.set_status_message(msg.into());
                    }
                    Err(e) => {
                        app.set_status_message(format!("Verification error: {}", e).into());
                    }
                }
            }
        });
    }

    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_run_benchmark(move || {
            if let Some(app) = app_weak.upgrade() {
                app.set_status_message("Running multi-core hardware benchmark...".into());
                let res = controller.run_benchmark();
                app.set_benchmark_speed(format!("{:.1} MB/s", res.throughput_mb_s).into());
                app.set_benchmark_duration(format!("{} ms", res.duration_ms).into());
                app.set_benchmark_score(format!("{}", res.score).into());
                app.set_show_benchmark(true);
                app.set_status_message("Benchmark complete".into());
            }
        });
    }

    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        app.on_navigate_folder(move |path| {
            controller.navigate_to(path.as_str());
            refresh();
        });
    }

    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        app.on_navigate_up(move || {
            controller.navigate_up();
            refresh();
        });
    }

    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        app.on_search_changed(move |query| {
            controller.set_search_query(query.as_str());
            refresh();
        });
    }

    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        app.on_entry_double_clicked(move |_idx| {
            let entries = controller.get_entries_in_current_dir();
            if let Some(item) = entries.get(_idx as usize) {
                if item.is_dir {
                    controller.navigate_to(&item.path);
                    refresh();
                }
            }
        });
    }

    app.on_donate_clicked(move || {
        let _ = std::process::Command::new("xdg-open")
            .arg("https://github.com/sponsors/saleesh4u")
            .spawn();
    });

    refresh_view();
    app.run()?;
    Ok(())
}

