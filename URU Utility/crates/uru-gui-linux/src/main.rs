// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u
// URU Archiving Suite - Native Linux Desktop GUI

use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use uru_app_state::{
    classify_selection, AppController, CollisionPolicy, SelectionTracker, ThemeMode,
};

slint::include_modules!();

fn sync_selection_ui(
    app: &AppWindow,
    controller: &AppController,
    selection: &SelectionTracker,
) {
    let entries_model = app.get_entries();
    let count = entries_model.row_count();
    for i in 0..count {
        if let Some(mut item) = entries_model.row_data(i) {
            let want = selection.selected.contains(&i);
            if item.is_selected != want {
                item.is_selected = want;
                entries_model.set_row_data(i, item);
            }
        }
    }

    let raw_entries = controller.get_entries_in_current_dir();
    let selected_paths = selection.selected_paths(&raw_entries);
    let prof = classify_selection(&selected_paths, controller.is_archive_mode());

    app.set_ctx_kind(prof.kind as i32);
    app.set_ctx_is_dir(prof.is_single_dir);
    app.set_ctx_single_stem(prof.single_archive_stem.clone().into());
    app.set_ctx_merge_base(prof.merged_base_name.clone().into());
    app.set_ctx_sel_count(selected_paths.len() as i32);
    app.set_ctx_arc_count(prof.archive_paths.len() as i32);
    app.set_ctx_item_count(raw_entries.len() as i32);

    if !controller.is_archive_mode() && !selected_paths.is_empty() {
        let out = controller
            .get_current_local_dir()
            .join(format!("{}.zur", prof.merged_base_name));
        app.set_new_arc_dest(out.to_string_lossy().to_string().into());
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = AppWindow::new()?;
    let controller = AppController::new();
    let selection = Rc::new(RefCell::new(SelectionTracker::default()));

    // 1. Initial Hardware Telemetry
    let hw = controller.get_hardware_status();
    app.set_simd_badge_text(hw.simd_badge.into());
    app.set_ram_badge_text(hw.ram_governor_badge.into());

    // 2. Refresh helper for dual-mode explorer & status
    let refresh_view = {
        let app_weak = app.as_weak();
        let controller = controller.clone();
        let selection = selection.clone();
        move || {
            let app = match app_weak.upgrade() {
                Some(a) => a,
                None => return,
            };

            selection.borrow_mut().clear();
            app.set_selected_index(-1);
            app.set_ctx_menu_open(false);
            app.set_ctx_submenu(0);

            let is_arc = controller.is_archive_mode();
            app.set_is_archive_mode(is_arc);

            let current_archive = controller.get_current_archive_path().unwrap_or_default();
            let archive_filename = if !current_archive.is_empty() {
                Path::new(&current_archive)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&current_archive)
                    .to_string()
            } else {
                "Local Disk Explorer".to_string()
            };
            app.set_current_archive_name(archive_filename.into());

            let display_path = controller.get_current_display_path();
            app.set_current_path_display(display_path.into());

            // Populate table entries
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
                    modified_str: e.modified_str.into(),
                    is_selected: false,
                });
            }
            app.set_entries(ModelRc::from(table_model));
            sync_selection_ui(&app, &controller, &selection.borrow());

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
            app.set_status_packed(
                if is_arc {
                    format!("Packed: {}", comp)
                } else {
                    "Local Disk".to_string()
                }
                .into(),
            );
            app.set_status_ratio(
                if is_arc {
                    format!("Ratio: {}", ratio)
                } else {
                    "Read/Write".to_string()
                }
                .into(),
            );

            // Build Info Modal Text
            let cur_arc_name = if !current_archive.is_empty() {
                Path::new(&current_archive)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Archive")
                    .to_string()
            } else {
                "Local Filesystem".to_string()
            };
            let cur_arc_path = if !current_archive.is_empty() {
                current_archive.clone()
            } else {
                controller
                    .get_current_local_dir()
                    .to_string_lossy()
                    .to_string()
            };
            let info = format!(
                "Container: {}\nPath: {}\nMode: {}\nTotal Entries: {}\nUncompressed Volume: {}\nPacked Volume: {}\nSpace Savings: {}\nIntegrity Engine: Reed-Solomon GF(2^16) + BLAKE3\nPlatform: Linux Native (Slint / Wayland / X11)",
                cur_arc_name,
                cur_arc_path,
                if is_arc { "Archive Container" } else { "Local Direct Explorer" },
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
            if p.is_dir() {
                controller.open_local_directory(&p);
            } else if let Ok(()) = controller.open_archive(&p) {
                app.set_status_message(format!("Loaded: {}", p.display()).into());
            }
            refresh_view();
        }
    }

    // 4. Connect Callbacks

    // Open Archive
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        let app_weak = app.as_weak();
        app.on_open_archive_dialog(move || {
            let file = rfd::FileDialog::new()
                .set_title("Open Archive - URU")
                .add_filter(
                    "All Supported Archives",
                    &[
                        "zur", "zip", "tar", "gz", "tgz", "zst", "tzst", "7z", "rar", "exe",
                    ],
                )
                .add_filter("Next-Gen ZUR Container (*.zur)", &["zur"])
                .add_filter("Standard ZIP (*.zip)", &["zip"])
                .add_filter(
                    "Tarball (*.tar, *.tar.gz, *.tar.zst)",
                    &["tar", "gz", "zst"],
                )
                .add_filter("7-Zip Archive (*.7z)", &["7z"])
                .pick_file();

            if let Some(path) = file {
                if let Some(app) = app_weak.upgrade() {
                    match controller.open_archive(&path) {
                        Ok(()) => {
                            app.set_status_message(
                                format!("Loaded archive: {}", path.display()).into(),
                            );
                            refresh();
                        }
                        Err(e) => {
                            app.set_status_message(format!("Error opening archive: {}", e).into());
                        }
                    }
                }
            }
        });
    }

    // Browse Local Directory
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        let app_weak = app.as_weak();
        app.on_open_local_dir_dialog(move || {
            let folder = rfd::FileDialog::new()
                .set_title("Select Local Directory to Browse - URU")
                .pick_folder();

            if let Some(path) = folder {
                controller.open_local_directory(&path);
                if let Some(app) = app_weak.upgrade() {
                    app.set_status_message(
                        format!("Browsing directory: {}", path.display()).into(),
                    );
                }
                refresh();
            }
        });
    }

    // Close Archive
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        let app_weak = app.as_weak();
        app.on_close_archive_action(move || {
            controller.close_archive();
            if let Some(app) = app_weak.upgrade() {
                app.set_status_message("Closed archive. Returned to local disk.".into());
            }
            refresh();
        });
    }

    // Extract All Action
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        let selection = selection.clone();
        let app_weak = app.as_weak();
        app.on_extract_dialog(move || {
            if let Some(app) = app_weak.upgrade() {
                let dest_str = app.get_extract_dest_path().to_string();
                let dest = PathBuf::from(&dest_str);
                let pwd_str = app.get_extract_password().to_string();
                let pwd = if pwd_str.is_empty() {
                    None
                } else {
                    Some(pwd_str.as_str())
                };

                if controller.is_archive_mode() {
                    app.set_status_message(format!("Extracting to {}...", dest.display()).into());
                    match controller.extract_all(&dest, pwd) {
                        Ok(()) => app.set_status_message(
                            format!("Successfully extracted to {}", dest.display()).into(),
                        ),
                        Err(e) => app.set_status_message(format!("Extraction error: {}", e).into()),
                    }
                } else {
                    let entries = controller.get_entries_in_current_dir();
                    let paths = selection.borrow().selected_paths(&entries);
                    let prof = classify_selection(&paths, false);
                    if prof.archive_paths.is_empty() {
                        app.set_status_message("Select one or more archive files to extract.".into());
                    } else if prof.archive_paths.len() == 1 {
                        match controller.extract_archive_file(&prof.archive_paths[0], &dest, pwd) {
                            Ok(()) => {
                                app.set_status_message(
                                    format!("Extracted to {}", dest.display()).into(),
                                );
                                refresh();
                            }
                            Err(e) => app.set_status_message(format!("Extraction error: {}", e).into()),
                        }
                    } else {
                        let sum = controller.batch_extract_separate(&prof.archive_paths, Some(&dest), false);
                        app.set_status_message(
                            format!("Batch extract: {}/{} succeeded ({} failed)", sum.succeeded, sum.total, sum.failed).into(),
                        );
                        refresh();
                    }
                }
            }
        });
    }

    // Create Archive Action
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        let selection = selection.clone();
        let app_weak = app.as_weak();
        app.on_create_archive_action(move |dest_name, format, level, password, parity| {
            if let Some(app) = app_weak.upgrade() {
                let out_path = PathBuf::from(dest_name.as_str());
                let cur_dir = controller.get_current_local_dir();
                let entries = controller.get_entries_in_current_dir();
                let selected_paths = selection.borrow().selected_paths(&entries);
                let inputs: Vec<PathBuf> = if !selected_paths.is_empty() && !controller.is_archive_mode() {
                    selected_paths
                } else {
                    vec![cur_dir]
                };
                let pwd = if password.is_empty() {
                    None
                } else {
                    Some(password.as_str())
                };

                app.set_status_message(
                    format!("Creating {} archive at {}...", format, out_path.display()).into(),
                );
                match controller.create_archive(
                    &out_path,
                    &inputs,
                    format.as_str(),
                    level as u32,
                    pwd,
                    parity as u8,
                ) {
                    Ok(()) => {
                        app.set_status_message(
                            format!("Archive created successfully: {}", out_path.display()).into(),
                        );
                        let _ = controller.open_archive(&out_path);
                        refresh();
                    }
                    Err(e) => {
                        app.set_status_message(format!("Archive creation error: {}", e).into());
                    }
                }
            }
        });
    }

    // Test Archive Integrity
    {
        let controller = controller.clone();
        let selection = selection.clone();
        let app_weak = app.as_weak();
        app.on_test_archive(move || {
            if let Some(app) = app_weak.upgrade() {
                app.set_status_message("Verifying archive integrity...".into());
                if controller.is_archive_mode() {
                    match controller.test_archive(None) {
                        Ok(msg) => app.set_status_message(msg.into()),
                        Err(e) => app.set_status_message(format!("Verification error: {}", e).into()),
                    }
                } else {
                    let entries = controller.get_entries_in_current_dir();
                    let paths = selection.borrow().selected_paths(&entries);
                    let prof = classify_selection(&paths, false);
                    if prof.archive_paths.is_empty() {
                        app.set_status_message("Select one or more archives to test.".into());
                    } else if prof.archive_paths.len() == 1 {
                        match controller.test_archive_file(&prof.archive_paths[0], None) {
                            Ok(msg) => app.set_status_message(msg.into()),
                            Err(e) => app.set_status_message(format!("Verification error: {}", e).into()),
                        }
                    } else {
                        let sum = controller.batch_test_archives(&prof.archive_paths);
                        app.set_status_message(
                            format!("Tested {} archives: {} OK, {} failed", sum.total, sum.succeeded, sum.failed).into(),
                        );
                    }
                }
            }
        });
    }

    // Scrub & Self-Heal Archive Integrity
    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_scrub_archive_action(move || {
            if let Some(app) = app_weak.upgrade() {
                app.set_status_message("Proactively scrubbing storage & repairing bit-rot...".into());
                match controller.scrub_archive(true, None) {
                    Ok(rep) => {
                        let msg = format!(
                            "Scrub Complete: {} blocks scanned, {} healthy, {} auto-healed, {} unrecoverable.",
                            rep.total_blocks, rep.healthy_blocks, rep.repaired_blocks, rep.unrecoverable_blocks
                        );
                        app.set_status_message(msg.into());
                    }
                    Err(e) => {
                        app.set_status_message(format!("Scrub error: {}", e).into());
                    }
                }
            }
        });
    }

    // Slim & Prune Developer Cruft
    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_slim_archive_action(move || {
            if let Some(app) = app_weak.upgrade() {
                if let Some(arc_path) = controller.get_current_archive_path() {
                    let out_path = format!("{}.slim.zur", arc_path.trim_end_matches(".zur"));
                    app.set_status_message("Pruning developer cruft & build caches...".into());
                    match controller.slim_archive(Path::new(&out_path)) {
                        Ok(rep) => {
                            let msg = format!(
                                "Cruft Pruned: Reclaimed {} bytes across {} files and {} directories -> {}",
                                rep.total_bytes_pruned, rep.total_files_pruned, rep.total_dirs_pruned, out_path
                            );
                            app.set_status_message(msg.into());
                        }
                        Err(e) => {
                            app.set_status_message(format!("Cruft slimming error: {}", e).into());
                        }
                    }
                } else {
                    app.set_status_message("No native ZUR archive open to slim.".into());
                }
            }
        });
    }

    // Run Checksum Inspector
    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_run_checksum_action(move || {
            if let Some(app) = app_weak.upgrade() {
                let target_path = if let Some(arc) = controller.get_current_archive_path() {
                    PathBuf::from(arc)
                } else {
                    let sel = app.get_selected_index();
                    let entries = controller.get_entries_in_current_dir();
                    if sel >= 0 && (sel as usize) < entries.len() {
                        controller
                            .get_current_local_dir()
                            .join(&entries[sel as usize].name)
                    } else if let Some(first) = entries.iter().find(|e| !e.is_dir) {
                        controller.get_current_local_dir().join(&first.name)
                    } else {
                        controller.get_current_local_dir()
                    }
                };

                match controller.compute_checksums(&target_path) {
                    Ok(res) => {
                        app.set_checksum_file_name(
                            Path::new(&res.path)
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string()
                                .into(),
                        );
                        app.set_checksum_size(res.size_str.into());
                        app.set_checksum_crc32(res.crc32.into());
                        app.set_checksum_sha256(res.sha256.into());
                        app.set_checksum_blake3(res.blake3.into());
                        app.set_show_checksum_dialog(true);
                        app.set_status_message("Checksum calculated single-pass".into());
                    }
                    Err(e) => {
                        app.set_status_message(format!("Checksum error: {}", e).into());
                    }
                }
            }
        });
    }

    // SpaceLens Volume Breakdown
    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_run_spacelens_action(move || {
            if let Some(app) = app_weak.upgrade() {
                let items = controller.compute_spacelens();
                let sl_model = Rc::new(VecModel::default());
                for it in items {
                    let pct_f = it
                        .pct_str
                        .trim_end_matches('%')
                        .parse::<f32>()
                        .unwrap_or(0.0)
                        / 100.0;
                    sl_model.push(SpaceLensSlintItem {
                        name: it.name.into(),
                        size_str: it.size_str.into(),
                        pct_str: it.pct_str.into(),
                        pct_val: pct_f,
                        is_dir: it.is_dir,
                    });
                }
                app.set_spacelens_items(ModelRc::from(sl_model));
                app.set_show_spacelens(true);
            }
        });
    }

    // Security & PRONOM Audit
    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_run_audit_action(move || {
            if let Some(app) = app_weak.upgrade() {
                match controller.run_security_audit() {
                    Ok(audit) => {
                        app.set_audit_total(format!("{}", audit.total_files).into());
                        app.set_audit_clean(format!("{}", audit.clean_files).into());
                        app.set_audit_threats(format!("{}", audit.cloaked_threats).into());
                        app.set_audit_details(audit.detail_report.into());
                        app.set_show_audit(true);
                    }
                    Err(e) => {
                        app.set_status_message(format!("Audit error: {}", e).into());
                    }
                }
            }
        });
    }

    // Shannon Byte-Entropy Visualizer
    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_run_entropy_action(move || {
            if let Some(app) = app_weak.upgrade() {
                let target_path = if let Some(arc) = controller.get_current_archive_path() {
                    PathBuf::from(arc)
                } else {
                    let sel = app.get_selected_index();
                    let entries = controller.get_entries_in_current_dir();
                    if sel >= 0 && (sel as usize) < entries.len() {
                        controller
                            .get_current_local_dir()
                            .join(&entries[sel as usize].name)
                    } else if let Some(first) = entries.iter().find(|e| !e.is_dir) {
                        controller.get_current_local_dir().join(&first.name)
                    } else {
                        controller.get_current_local_dir()
                    }
                };

                match controller.compute_entropy(&target_path) {
                    Ok(ent) => {
                        app.set_entropy_file_name(
                            Path::new(&target_path)
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string()
                                .into(),
                        );
                        app.set_entropy_score_str(
                            format!("{:.2} bits/byte", ent.overall_entropy).into(),
                        );
                        app.set_entropy_verdict(ent.verdict.into());
                        let summary = ent
                            .blocks
                            .iter()
                            .map(|b| format!("{:.1}", b))
                            .collect::<Vec<_>>()
                            .join("  •  ");
                        app.set_entropy_blocks_summary(summary.into());
                        app.set_show_entropy(true);
                    }
                    Err(e) => {
                        app.set_status_message(format!("Entropy error: {}", e).into());
                    }
                }
            }
        });
    }

    // FUSE Virtual Mount Controller
    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_toggle_mount_action(move || {
            if let Some(app) = app_weak.upgrade() {
                if let Some(arc) = controller.get_current_archive_path() {
                    let mount_dir = PathBuf::from("/tmp/uru_mount");
                    if app.get_mount_is_active() {
                        let _ = controller.unmount_archive(&mount_dir);
                        app.set_mount_is_active(false);
                        app.set_mount_status_message("Unmounted successfully".into());
                    } else {
                        match controller.mount_archive(Path::new(&arc), &mount_dir) {
                            Ok(()) => {
                                app.set_mount_is_active(true);
                                app.set_mount_point_path(
                                    mount_dir.to_string_lossy().to_string().into(),
                                );
                                app.set_mount_status_message(
                                    format!("Mounted at {}", mount_dir.display()).into(),
                                );
                            }
                            Err(e) => {
                                app.set_mount_status_message(format!("Mount error: {}", e).into());
                            }
                        }
                    }
                } else {
                    app.set_mount_status_message("Open an archive first before mounting".into());
                }
            }
        });
    }

    // Archive Semantic Diff Controller
    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_open_diff_dialog({
            let controller = controller.clone();
            let app_weak = app_weak.clone();
            move || {
                if let Some(app) = app_weak.upgrade() {
                    if let Some(arc) = controller.get_current_archive_path() {
                        let fname = Path::new(&arc).file_name().unwrap_or_default().to_string_lossy().to_string();
                        app.set_diff_archive_a_path(arc.into());
                        app.set_diff_archive_a_name(fname.into());
                    }
                    app.set_show_diff(true);
                }
            }
        });

        app.on_browse_diff_a_action({
            let app_weak = app_weak.clone();
            move || {
                let file = rfd::FileDialog::new()
                    .set_title("Select Baseline Archive A - URU")
                    .add_filter("Archives (*.zur, *.zip, *.tar, *.7z)", &["zur", "zip", "tar", "gz", "zst", "7z"])
                    .pick_file();
                if let Some(p) = file {
                    if let Some(app) = app_weak.upgrade() {
                        let fname = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                        app.set_diff_archive_a_path(p.to_string_lossy().to_string().into());
                        app.set_diff_archive_a_name(fname.into());
                    }
                }
            }
        });

        app.on_browse_diff_b_action({
            let app_weak = app_weak.clone();
            move || {
                let file = rfd::FileDialog::new()
                    .set_title("Select Target Archive B - URU")
                    .add_filter("Archives (*.zur, *.zip, *.tar, *.7z)", &["zur", "zip", "tar", "gz", "zst", "7z"])
                    .pick_file();
                if let Some(p) = file {
                    if let Some(app) = app_weak.upgrade() {
                        let fname = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                        app.set_diff_archive_b_path(p.to_string_lossy().to_string().into());
                        app.set_diff_archive_b_name(fname.into());
                    }
                }
            }
        });

        app.on_run_diff_action({
            let controller = controller.clone();
            let app_weak = app_weak.clone();
            move |path_a, path_b| {
                if let Some(app) = app_weak.upgrade() {
                    let p_a = PathBuf::from(path_a.as_str());
                    let p_b = PathBuf::from(path_b.as_str());
                    if !p_a.exists() || !p_b.exists() {
                        app.set_status_message("Both Archive A and Archive B must be selected and exist on disk.".into());
                        return;
                    }

                    match controller.diff_archives(&p_a, &p_b) {
                        Ok(report) => {
                            app.set_diff_summary_added(format!("{}", report.added_count).into());
                            app.set_diff_summary_removed(format!("{}", report.removed_count).into());
                            app.set_diff_summary_modified(format!("{}", report.modified_count).into());
                            app.set_diff_summary_delta(report.net_delta_str.into());
                            app.set_diff_similarity_str(format!("{:.1}%", report.similarity_percentage).into());

                            let diff_model = Rc::new(VecModel::default());
                            for e in report.entries {
                                diff_model.push(DiffEntrySlint {
                                    name: e.name.into(),
                                    change_type: e.change_type.into(),
                                    size_a_str: e.size_a_str.into(),
                                    size_b_str: e.size_b_str.into(),
                                    delta_str: e.delta_str.into(),
                                    is_migration: e.is_migration,
                                    migration_note: e.migration_note.into(),
                                });
                            }
                            app.set_diff_entries(ModelRc::from(diff_model));
                            app.set_status_message(format!("Semantic comparison completed with {:.1}% similarity.", report.similarity_percentage).into());
                        }
                        Err(e) => {
                            app.set_status_message(format!("Diff comparison error: {}", e).into());
                        }
                    }
                }
            }
        });
    }

    // PDK C-ABI Plugin Manager Controller
    {
        let controller = controller.clone();
        let app_weak = app.as_weak();

        let refresh_plugins = {
            let controller = controller.clone();
            let app_weak = app_weak.clone();
            move || {
                if let Some(app) = app_weak.upgrade() {
                    let plugins = controller.list_plugins();
                    let p_model = Rc::new(VecModel::default());
                    for p in plugins {
                        p_model.push(PluginSlintItem {
                            name: p.name.into(),
                            version: p.version.into(),
                            author: p.author.into(),
                            description: p.description.into(),
                            category: p.category.into(),
                            status_badge: p.status_badge.into(),
                            is_active: p.is_active,
                            file_path: p.file_path.into(),
                        });
                    }
                    app.set_plugin_items(ModelRc::from(p_model));
                    app.set_show_plugins(true);
                }
            }
        };

        app.on_refresh_plugins_action({
            let refresh = refresh_plugins.clone();
            move || {
                refresh();
            }
        });

        app.on_install_plugin_dialog_action({
            let controller = controller.clone();
            let app_weak = app_weak.clone();
            let refresh = refresh_plugins.clone();
            move || {
                let file = rfd::FileDialog::new()
                    .set_title("Select Plugin Package to Install - URU")
                    .add_filter("URU Plugin Packages (*.npack, *.so, *.dylib)", &["npack", "so", "dylib"])
                    .pick_file();

                if let Some(path) = file {
                    match controller.install_plugin(&path) {
                        Ok(msg) => {
                            if let Some(app) = app_weak.upgrade() {
                                app.set_status_message(msg.into());
                            }
                            refresh();
                        }
                        Err(e) => {
                            if let Some(app) = app_weak.upgrade() {
                                app.set_status_message(format!("Plugin install failed: {}", e).into());
                            }
                        }
                    }
                }
            }
        });
    }

    // Theme Switcher Action
    {
        let controller = controller.clone();
        let app_weak = app.as_weak();
        app.on_change_theme_action(move |theme_idx| {
            if let Some(app) = app_weak.upgrade() {
                app.set_active_theme(theme_idx);
                let theme = match theme_idx {
                    1 => ThemeMode::MidnightEmerald,
                    2 => ThemeMode::CyberpunkPurple,
                    3 => ThemeMode::TitaniumSilver,
                    _ => ThemeMode::ObsidianGold,
                };
                controller.set_theme(theme);
            }
        });
    }

    // Run Multi-Core Benchmark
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

    // Directory Tree Navigation
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        app.on_navigate_folder(move |path| {
            controller.navigate_to(path.as_str());
            refresh();
        });
    }

    // Navigate Up One Level
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        app.on_navigate_up(move || {
            controller.navigate_up();
            refresh();
        });
    }

    // Live Search Filter
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        app.on_search_changed(move |query| {
            controller.set_search_query(query.as_str());
            refresh();
        });
    }

    // Double-click Navigation & Smart Open
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        let app_weak = app.as_weak();
        app.on_entry_double_clicked(move |idx| {
            let entries = controller.get_entries_in_current_dir();
            if let Some(item) = entries.get(idx as usize) {
                if item.is_dir {
                    controller.navigate_to(&item.path);
                    refresh();
                } else {
                    let lower = item.name.to_lowercase();
                    if lower.ends_with(".zur")
                        || lower.ends_with(".zip")
                        || lower.ends_with(".tar")
                        || lower.ends_with(".gz")
                        || lower.ends_with(".zst")
                        || lower.ends_with(".7z")
                        || lower.ends_with(".rar")
                    {
                        let arc_path = if !controller.is_archive_mode() {
                            controller.get_current_local_dir().join(&item.name)
                        } else {
                            PathBuf::from(&item.path)
                        };
                        if let Ok(()) = controller.open_archive(&arc_path) {
                            if let Some(app) = app_weak.upgrade() {
                                app.set_status_message(
                                    format!("Opened archive: {}", arc_path.display()).into(),
                                );
                            }
                            refresh();
                        }
                    }
                }
            }
        });
    }

    // Select All
    {
        let controller = controller.clone();
        let selection = selection.clone();
        let app_weak = app.as_weak();
        app.on_select_all_action(move || {
            if let Some(app) = app_weak.upgrade() {
                let len = app.get_entries().row_count();
                selection.borrow_mut().select_all(len);
                sync_selection_ui(&app, &controller, &selection.borrow());
                if len > 0 {
                    app.set_selected_index(0);
                }
                app.set_status_message(format!("Selected all {} items.", len).into());
            }
        });
    }

    // Deselect All
    {
        let controller = controller.clone();
        let selection = selection.clone();
        let app_weak = app.as_weak();
        app.on_deselect_all_action(move || {
            if let Some(app) = app_weak.upgrade() {
                selection.borrow_mut().clear();
                sync_selection_ui(&app, &controller, &selection.borrow());
                app.set_selected_index(-1);
                app.set_status_message("Deselected.".into());
            }
        });
    }

    // Multi-Select Row Click
    let drag_base = Rc::new(RefCell::new(Vec::<usize>::new()));
    {
        let controller = controller.clone();
        let selection = selection.clone();
        let drag_base = drag_base.clone();
        let app_weak = app.as_weak();
        app.on_row_clicked(move |idx, ctrl, shift| {
            if let Some(app) = app_weak.upgrade() {
                let len = app.get_entries().row_count();
                if idx >= 0 {
                    if ctrl {
                        *drag_base.borrow_mut() = selection.borrow().selected.iter().copied().collect();
                    } else {
                        drag_base.borrow_mut().clear();
                    }
                    selection.borrow_mut().click(len, idx as usize, ctrl, shift);
                    sync_selection_ui(&app, &controller, &selection.borrow());
                }
            }
        });
    }

    // Left-Click Marquee Drag Selection
    {
        let controller = controller.clone();
        let selection = selection.clone();
        let drag_base = drag_base.clone();
        let app_weak = app.as_weak();
        app.on_row_drag_select(move |anchor, current| {
            if let Some(app) = app_weak.upgrade() {
                let len = app.get_entries().row_count();
                if len > 0 && anchor >= 0 {
                    let a = (anchor as usize).min(len - 1);
                    let c = if current < 0 { 0 } else { (current as usize).min(len - 1) };
                    selection.borrow_mut().drag_select(len, a, c, &drag_base.borrow());
                    sync_selection_ui(&app, &controller, &selection.borrow());
                }
            }
        });
    }

    // Context-Aware Right Click
    {
        let controller = controller.clone();
        let selection = selection.clone();
        let app_weak = app.as_weak();
        app.on_row_right_clicked(move |idx, x, y| {
            if let Some(app) = app_weak.upgrade() {
                let len = app.get_entries().row_count();
                if idx < 0 {
                    selection.borrow_mut().clear();
                    app.set_selected_index(-1);
                } else {
                    selection.borrow_mut().right_click(len, idx as usize);
                }
                sync_selection_ui(&app, &controller, &selection.borrow());
                app.set_ctx_menu_x(x);
                app.set_ctx_menu_y(y);
                app.set_ctx_submenu(0);
                app.set_ctx_menu_open(true);
            }
        });
    }

    // Unified Context Action Dispatcher
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        let selection = selection.clone();
        let app_weak = app.as_weak();
        app.on_ctx_action(move |action| {
            let app = match app_weak.upgrade() {
                Some(a) => a,
                None => return,
            };
            app.set_ctx_menu_open(false);
            app.set_ctx_submenu(0);

            let entries = controller.get_entries_in_current_dir();
            let paths = selection.borrow().selected_paths(&entries);
            let prof = classify_selection(&paths, controller.is_archive_mode());
            let cur_dir = controller.get_current_local_dir();

            match action.as_str() {
                "open" => {
                    if let Some(p) = paths.first() {
                        if p.is_dir() {
                            controller.navigate_to(&p.to_string_lossy());
                            refresh();
                        } else if controller.open_archive(p).is_ok() {
                            app.set_status_message(format!("Opened archive: {}", p.display()).into());
                            refresh();
                        }
                    }
                }
                "extract-dialog" => {
                    if let Some(arc) = prof.archive_paths.first() {
                        let parent = arc.parent().unwrap_or(&cur_dir);
                        app.set_extract_dest_path(parent.join(&prof.single_archive_stem).to_string_lossy().to_string().into());
                    }
                    app.set_show_extract_dialog(true);
                }
                "extract-here" => {
                    if let Some(arc) = prof.archive_paths.first() {
                        let dest = arc.parent().unwrap_or(&cur_dir).to_path_buf();
                        match controller.extract_archive_file(arc, &dest, None) {
                            Ok(()) => {
                                app.set_status_message(format!("Extracted {} here.", arc.display()).into());
                                refresh();
                            }
                            Err(e) => app.set_status_message(format!("Extract error: {}", e).into()),
                        }
                    }
                }
                "extract-subfolder" => {
                    if let Some(arc) = prof.archive_paths.first() {
                        let dest = arc.parent().unwrap_or(&cur_dir).join(&prof.single_archive_stem);
                        match controller.extract_archive_file(arc, &dest, None) {
                            Ok(()) => {
                                app.set_status_message(format!("Extracted to {}", dest.display()).into());
                                refresh();
                            }
                            Err(e) => app.set_status_message(format!("Extract error: {}", e).into()),
                        }
                    }
                }
                "test-single" => {
                    if controller.is_archive_mode() {
                        app.invoke_test_archive();
                    } else if let Some(arc) = prof.archive_paths.first() {
                        match controller.test_archive_file(arc, None) {
                            Ok(msg) => app.set_status_message(msg.into()),
                            Err(e) => app.set_status_message(format!("Test error: {}", e).into()),
                        }
                    }
                }
                "add-zur" | "add-zip" => {
                    if !paths.is_empty() {
                        let ext = if action == "add-zip" { "zip" } else { "zur" };
                        let out = cur_dir.join(format!("{}.{}", prof.merged_base_name, ext));
                        match controller.create_archive(&out, &paths, ext, 6, None, if ext == "zur" { 5 } else { 0 }) {
                            Ok(()) => {
                                app.set_status_message(format!("Created {}", out.display()).into());
                                refresh();
                            }
                            Err(e) => app.set_status_message(format!("Compression error: {}", e).into()),
                        }
                    }
                }
                "add-dialog" => {
                    let base = if prof.merged_base_name.is_empty() { "Archive".to_string() } else { prof.merged_base_name.clone() };
                    app.set_new_arc_dest(cur_dir.join(format!("{}.zur", base)).to_string_lossy().to_string().into());
                    app.set_show_new_archive(true);
                }
                "batch-add-sep-zur" | "batch-add-sep-zip" | "batch-add-sep-7z" | "batch-add-sep-tarzst" => {
                    let fmt = match action.as_str() {
                        "batch-add-sep-zip" => "zip",
                        "batch-add-sep-7z" => "7z",
                        "batch-add-sep-tarzst" => "tar.zst",
                        _ => "zur",
                    };
                    let sum = controller.batch_compress_separate(&paths, fmt, 6, if fmt == "zur" { 5 } else { 0 });
                    app.set_status_message(format!("Separate archives (.{}): {}/{} succeeded ({} failed)", fmt, sum.succeeded, sum.total, sum.failed).into());
                    refresh();
                }
                "batch-extract-sep" => {
                    let sum = controller.batch_extract_separate(&prof.archive_paths, None, false);
                    app.set_status_message(format!("Extracted separate folders: {}/{} succeeded ({} failed)", sum.succeeded, sum.total, sum.failed).into());
                    refresh();
                }
                "batch-extract-sep-pick" => {
                    if let Some(root) = rfd::FileDialog::new().set_title("Choose Destination Root for Separate Folders").pick_folder() {
                        let sum = controller.batch_extract_separate(&prof.archive_paths, Some(&root), false);
                        app.set_status_message(format!("Extracted separate folders to {}: {}/{} succeeded", root.display(), sum.succeeded, sum.total).into());
                        refresh();
                    }
                }
                "batch-extract-here" => {
                    let sum = controller.batch_extract_separate(&prof.archive_paths, None, true);
                    app.set_status_message(format!("Extract All Here: {}/{} succeeded ({} failed)", sum.succeeded, sum.total, sum.failed).into());
                    refresh();
                }
                "batch-extract-merged-rename" | "batch-extract-merged-overwrite" | "batch-extract-merged-skip" => {
                    let policy = match action.as_str() {
                        "batch-extract-merged-overwrite" => CollisionPolicy::Overwrite,
                        "batch-extract-merged-skip" => CollisionPolicy::Skip,
                        _ => CollisionPolicy::AutoRename,
                    };
                    if let Some(dest) = rfd::FileDialog::new().set_title("Extract All Archives into Single Folder").pick_folder() {
                        let sum = controller.batch_extract_merged(&prof.archive_paths, &dest, policy);
                        app.set_status_message(format!("Merged extraction into {}: {}/{} succeeded ({} failed)", dest.display(), sum.succeeded, sum.total, sum.failed).into());
                        refresh();
                    }
                }
                "batch-test" => {
                    let sum = controller.batch_test_archives(&prof.archive_paths);
                    app.set_status_message(format!("Tested {} archives: {} OK, {} failed", sum.total, sum.succeeded, sum.failed).into());
                }
                "compare-two" => {
                    if prof.archive_paths.len() == 2 {
                        let a = &prof.archive_paths[0];
                        let b = &prof.archive_paths[1];
                        app.set_diff_archive_a_path(a.to_string_lossy().to_string().into());
                        app.set_diff_archive_b_path(b.to_string_lossy().to_string().into());
                        app.set_diff_archive_a_name(a.file_name().unwrap_or_default().to_string_lossy().to_string().into());
                        app.set_diff_archive_b_name(b.file_name().unwrap_or_default().to_string_lossy().to_string().into());
                        app.set_show_diff(true);
                        app.invoke_run_diff_action(
                            a.to_string_lossy().to_string().into(),
                            b.to_string_lossy().to_string().into(),
                        );
                    }
                }
                "checksum" => app.invoke_run_checksum_action(),
                "copy-path" => app.invoke_copy_path_action(),
                "select-all" => app.invoke_select_all_action(),
                "refresh" => refresh(),
                "delete" => app.invoke_delete_entry_action(app.get_selected_index()),
                _ => {}
            }
        });
    }

    // Copy Path to Clipboard
    {
        let controller = controller.clone();
        let selection = selection.clone();
        let app_weak = app.as_weak();
        app.on_copy_path_action(move || {
            if let Some(app) = app_weak.upgrade() {
                let entries = controller.get_entries_in_current_dir();
                let paths = selection.borrow().selected_paths(&entries);
                let text = if !paths.is_empty() {
                    if !controller.is_archive_mode() {
                        paths.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>().join("\n")
                    } else {
                        let arc = controller.get_current_archive_path().unwrap_or_default();
                        paths.iter().map(|p| format!("{}:/{}", arc, p.to_string_lossy())).collect::<Vec<_>>().join("\n")
                    }
                } else {
                    let idx = app.get_selected_index();
                    if idx >= 0 {
                        if let Some(item) = entries.get(idx as usize) {
                            if !controller.is_archive_mode() {
                                item.path.clone()
                            } else {
                                format!("{}:/{}", controller.get_current_archive_path().unwrap_or_default(), item.path)
                            }
                        } else {
                            controller.get_current_display_path()
                        }
                    } else {
                        controller.get_current_display_path()
                    }
                };
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    let _ = cb.set_text(&text);
                    app.set_status_message("Copied path(s) to clipboard.".into());
                } else {
                    app.set_status_message(format!("Selected: {}", text).into());
                }
            }
        });
    }

    // Delete Selected Entry / Entries
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        let selection = selection.clone();
        let app_weak = app.as_weak();
        app.on_delete_entry_action(move |idx| {
            if let Some(app) = app_weak.upgrade() {
                let entries = controller.get_entries_in_current_dir();
                let mut targets = selection.borrow().selected_paths(&entries);
                if targets.is_empty() && idx >= 0 {
                    if let Some(item) = entries.get(idx as usize) {
                        targets.push(PathBuf::from(&item.path));
                    }
                }
                if !targets.is_empty() {
                    let mut ok = 0usize;
                    let mut last_err = None;
                    for p in &targets {
                        match controller.delete_entry(&p.to_string_lossy()) {
                            Ok(()) => ok += 1,
                            Err(e) => last_err = Some(e),
                        }
                    }
                    if let Some(e) = last_err {
                        app.set_status_message(format!("Deleted {}, error: {}", ok, e).into());
                    } else {
                        app.set_status_message(format!("Deleted {} item(s).", ok).into());
                    }
                    app.set_selected_index(-1);
                    refresh();
                }
            }
        });
    }

    // Column Sort Action
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        let app_weak = app.as_weak();
        app.on_sort_by_action(move |col_id| {
            let sort_col = match col_id {
                1 => uru_app_state::SortColumn::Size,
                2 => uru_app_state::SortColumn::Packed,
                3 => uru_app_state::SortColumn::Modified,
                4 => uru_app_state::SortColumn::Format,
                _ => uru_app_state::SortColumn::Name,
            };
            controller.set_sort(sort_col);
            let (_col, asc) = controller.get_sort();
            if let Some(app) = app_weak.upgrade() {
                app.set_sort_column(col_id);
                app.set_sort_ascending(asc);
                app.set_status_message(format!("Sorted by column {}.", col_id).into());
            }
            refresh();
        });
    }

    // Quick Bookmarks Navigation
    {
        let controller = controller.clone();
        let refresh = refresh_view.clone();
        let app_weak = app.as_weak();
        app.on_quick_bookmark(move |bm| {
            let target_path = match bm.as_str() {
                "home" => std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("/")),
                "desktop" => std::env::var_os("HOME")
                    .map(|h| PathBuf::from(h).join("Desktop"))
                    .unwrap_or_else(|| PathBuf::from("/")),
                "documents" => std::env::var_os("HOME")
                    .map(|h| PathBuf::from(h).join("Documents"))
                    .unwrap_or_else(|| PathBuf::from("/")),
                "downloads" => std::env::var_os("HOME")
                    .map(|h| PathBuf::from(h).join("Downloads"))
                    .unwrap_or_else(|| PathBuf::from("/")),
                _ => PathBuf::from("/"),
            };

            if target_path.exists() {
                if controller.is_archive_mode() {
                    controller.close_archive();
                }
                controller.open_local_directory(&target_path);
                if let Some(app) = app_weak.upgrade() {
                    app.set_status_message(
                        format!("Navigated to {}", target_path.display()).into(),
                    );
                }
                refresh();
            }
        });
    }

    // Donate / Support
    app.on_donate_clicked(move || {
        let _ = std::process::Command::new("xdg-open")
            .arg("https://github.com/sponsors/saleesh4u")
            .spawn();
    });

    // Open GitHub repo / contribute to Linux GUI
    app.on_open_repo_clicked(move || {
        let _ = std::process::Command::new("xdg-open")
            .arg("https://github.com/sumatrasys/ZUR-URU")
            .spawn();
    });

    // Exit application
    app.on_exit_app(move || {
        std::process::exit(0);
    });

    // Initial load
    refresh_view();
    app.run()?;
    Ok(())
}
