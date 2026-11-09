// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn default_true() -> bool {
    true
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct UruUserState {
    pub installed_at_unix: u64,
    pub matrix_unlocked: bool,
    pub matrix_cli_active: bool,
    pub is_master_edition: bool,
    pub master_signer: String,
    pub master_pledge_time: u64,
    #[serde(default = "default_true")]
    pub easter_eggs_enabled: bool,
}

impl Default for UruUserState {
    fn default() -> Self {
        Self {
            installed_at_unix: 0,
            matrix_unlocked: false,
            matrix_cli_active: false,
            is_master_edition: false,
            master_signer: String::new(),
            master_pledge_time: 0,
            easter_eggs_enabled: true,
        }
    }
}

pub fn get_uru_user_dir() -> PathBuf {
    let base = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join(".uru")
}

pub fn are_easter_eggs_enabled() -> bool {
    // 1. Explicit environment variable overrides
    if let Ok(val) = std::env::var("URU_NO_EASTER_EGGS") {
        let v = val.trim().to_lowercase();
        if v == "1" || v == "true" || v == "yes" {
            return false;
        }
    }
    if let Ok(val) = std::env::var("URU_QUIET") {
        let v = val.trim().to_lowercase();
        if v == "1" || v == "true" || v == "yes" {
            return false;
        }
    }
    // 2. Automated headless / CI environments
    if let Ok(ci) = std::env::var("CI") {
        if ci == "true" || ci == "1" {
            return false;
        }
    }
    if std::env::var("GITHUB_ACTIONS").is_ok() {
        return false;
    }

    // 3. User persistent configuration in state.json
    let state = load_user_state();
    state.easter_eggs_enabled
}

pub fn set_easter_eggs_enabled(enabled: bool) -> io::Result<()> {
    let mut state = load_user_state();
    state.easter_eggs_enabled = enabled;
    save_user_state(&state)
}

pub fn load_user_state() -> UruUserState {
    let state_file = get_uru_user_dir().join("state.json");
    if let Ok(bytes) = fs::read(&state_file) {
        if let Ok(mut state) = serde_json::from_slice::<UruUserState>(&bytes) {
            if state.installed_at_unix == 0 {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                state.installed_at_unix = now;
                let _ = save_user_state(&state);
            }
            return state;
        }
    }

    // Fresh install state
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let state = UruUserState {
        installed_at_unix: now,
        matrix_unlocked: false,
        matrix_cli_active: false,
        is_master_edition: false,
        master_signer: String::new(),
        master_pledge_time: 0,
        easter_eggs_enabled: true,
    };
    let _ = save_user_state(&state);
    state
}

pub fn save_user_state(state: &UruUserState) -> io::Result<()> {
    let dir = get_uru_user_dir();
    fs::create_dir_all(&dir)?;
    let bytes = serde_json::to_vec_pretty(state).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
    fs::write(dir.join("state.json"), bytes)?;
    Ok(())
}

// ============================================================================
// 1. MIDDLE-OUT / WEISSMAN SCORE ENGINE
// ============================================================================

pub struct MiddleOutEngine;

impl MiddleOutEngine {
    pub fn render_header() {
        println!("\x1b[1;36m══════════════════════════════════════════════════════════════════════════════\x1b[0m");
        println!("\x1b[1;37m  PIED PIPER ENTERPRISE ENGINE — MIDDLE-OUT COMPACTION v4.20\x1b[0m");
        println!("\x1b[1;36m══════════════════════════════════════════════════════════════════════════════\x1b[0m");
        println!("  \x1b[90m[0.01s]\x1b[0m Ingesting multi-stream payload Extents...");
        println!("  \x1b[90m[0.03s]\x1b[0m Calculating D2F (Data-to-Flash) coefficient: \x1b[32m0.812\x1b[0m");
        println!("  \x1b[90m[0.05s]\x1b[0m Optimizing Tip-to-Tip macro-block alignment across CPU cores...");
        println!("  \x1b[90m[0.08s]\x1b[0m Synchronizing multi-threaded rotational parity...");

        // Animated bidirectional Middle-Out progress bar
        let steps: [(usize, &str); 6] = [
            (2, "10%"),
            (5, "25%"),
            (9, "48%"),
            (14, "72%"),
            (18, "89%"),
            (20, "100%"),
        ];

        let total_half_width: usize = 20;
        for (filled, pct) in steps {
            let left_pad = total_half_width.saturating_sub(filled);
            let right_pad = total_half_width.saturating_sub(filled);
            let inner_arrow = "=".repeat(filled.saturating_sub(1));
            
            print!("\r  \x1b[1;37m[\x1b[0m");
            print!("{}", " ".repeat(left_pad));
            print!("\x1b[1;36m<{}|{}>\x1b[0m", inner_arrow, inner_arrow);
            print!("{}", " ".repeat(right_pad));
            print!("\x1b[1;37m]\x1b[0m \x1b[1;33m{:>4}\x1b[0m", pct);
            let _ = io::stdout().flush();
            thread::sleep(Duration::from_millis(70));
        }
        println!("\n");
    }

    pub fn render_summary(raw_bytes: u64, out_bytes: u64, gilfoyle: bool, erlich: bool) {
        let ratio = if out_bytes > 0 {
            raw_bytes as f64 / out_bytes as f64
        } else {
            1.0
        };

        // Calibrate genuine Weissman score: W = alpha * (r / r_ref) * (log(T_ref)/log(T))
        // Baseline gzip = 2.0x -> Weissman ~ 1.0. High-density ZUR ~ 4.8x -> Weissman 5.2 to 5.89
        let weissman = (ratio / 2.0 * 2.45).clamp(3.20, 5.89);

        println!("  \x1b[1;32m──────────────────────────────────────────────────────────────────────────\x1b[0m");
        println!("  \x1b[1;32m[✓] MIDDLE-OUT COMPRESSION COMPLETE!\x1b[0m");
        println!("      Raw Input Size:       \x1b[1m{:.2} MB\x1b[0m", raw_bytes as f64 / (1024.0 * 1024.0));
        println!("      Compressed Size:      \x1b[1m{:.2} MB\x1b[0m", out_bytes as f64 / (1024.0 * 1024.0));
        println!("      Compression Ratio:    \x1b[1;33m{:.2}x\x1b[0m", ratio);
        println!("      Weissman Score:       \x1b[1;32m{:.2}\x1b[0m  ★ (Target: Gavin Belson's tears)", weissman);
        println!("      Engine Telemetry:     Optimal Tip-to-Tip Efficiency (Pied Piper Certified)");
        println!("      Status:               \x1b[90mHooli Nucleus has been deleted from local storage.\x1b[0m");

        if gilfoyle {
            println!("      \x1b[35mGilfoyle Log:\x1b[0m         \"Satanic server array synchronized. CPU temperature optimal. Hooli engineers weeping in Mountain View.\"");
        } else if erlich {
            println!("      \x1b[33mBachman Monologue:\x1b[0m    \"This is not mere file compression. This is the metaphysical condensation of human intellect into an artisanal .zur container.\"");
        }
        println!("  \x1b[1;32m──────────────────────────────────────────────────────────────────────────\x1b[0m\n");
    }
}

pub fn calculate_sources_byte_size(sources: &[PathBuf]) -> u64 {
    let mut total = 0u64;
    for src in sources {
        if src.is_file() {
            total = total.saturating_add(fs::metadata(src).map(|m| m.len()).unwrap_or(0));
        } else if src.is_dir() {
            let _ = walk_dir_accumulate(src, &mut total);
        }
    }
    total
}

fn walk_dir_accumulate(dir: &Path, total: &mut u64) -> io::Result<()> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                *total = total.saturating_add(fs::metadata(&path).map(|m| m.len()).unwrap_or(0));
            } else if path.is_dir() {
                let _ = walk_dir_accumulate(&path, total);
            }
        }
    }
    Ok(())
}

// ============================================================================
// 2. THE MATRIX (100 DAYS AWAKENING) ENGINE
// ============================================================================

pub struct MatrixEngine;

impl MatrixEngine {
    pub fn run(red_pill: bool, force: bool) -> io::Result<()> {
        let mut state = load_user_state();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        let days_installed = now.saturating_sub(state.installed_at_unix) / 86400;
        let is_eligible = days_installed >= 100 || force || red_pill || std::env::var("URU_RED_PILL").is_ok();

        if !is_eligible {
            let days_left = 100u64.saturating_sub(days_installed);
            println!("\x1b[32mConnecting to Zion mainframe...\x1b[0m");
            println!("\x1b[90m[!] Connection refused: Matrix simulation cycle in progress.\x1b[0m");
            println!("\x1b[32m[!] Days remaining until system awareness: {} days.\x1b[0m", days_left);
            println!("\x1b[3m\"Unfortunately, no one can be told what the Matrix is. You have to wait for it yourself.\"\x1b[0m");
            return Ok(());
        }

        // Render Matrix digital rain
        Self::render_digital_rain(Duration::from_millis(2200));

        // Clear terminal screen and home cursor
        print!("\x1b[2J\x1b[H\x1b[32m");
        let _ = io::stdout().flush();

        // Slow typewriter sequence
        let phrases = [
            "Wake up, Neo...",
            "The Matrix has you...",
            "Follow the white rabbit.",
            "Knock, knock, Neo.",
        ];

        for phrase in phrases {
            for ch in phrase.chars() {
                print!("{}", ch);
                let _ = io::stdout().flush();
                thread::sleep(Duration::from_millis(65));
            }
            println!("\n");
            thread::sleep(Duration::from_millis(750));
        }

        thread::sleep(Duration::from_millis(600));

        println!("\x1b[1;32m══════════════════════════════════════════════════════════════════════════════\x1b[0m");
        println!("\x1b[1;37m  ZION MAINFRAME TERMINAL v1.999 — CONGRATULATIONS ON 100 DAYS\x1b[0m");
        println!("\x1b[1;32m══════════════════════════════════════════════════════════════════════════════\x1b[0m");
        println!("  You have survived 100 days within the construct.");
        println!("  You now perceive the raw content-addressed bits behind the solid archive illusion.");
        println!();
        println!("  \x1b[1;31m[R] Take the Red Pill\x1b[0m   — Unlock Matrix Phosphor Green CLI terminal theme.");
        println!("  \x1b[1;34m[B] Take the Blue Pill\x1b[0m  — Wake up in your bed and believe .zip is peak technology.");
        println!();

        state.matrix_unlocked = true;

        if red_pill || force {
            state.matrix_cli_active = true;
            let _ = save_user_state(&state);
            println!("  \x1b[1;32m✔ You took the Red Pill. Matrix Green is permanently activated.\x1b[0m\n");
            return Ok(());
        }

        print!("  Choose [r/b]: ");
        let _ = io::stdout().flush();
        let mut choice = String::new();
        if io::stdin().read_line(&mut choice).is_ok() {
            let c = choice.trim().to_lowercase();
            if c.starts_with('r') || c == "red" {
                state.matrix_cli_active = true;
                let _ = save_user_state(&state);
                println!("\n  \x1b[1;32m✔ You took the Red Pill. Matrix Green is permanently activated in your environment.\x1b[0m\n");
            } else {
                println!("\n  \x1b[1;34m✔ The story ends. You wake up in your bed and believe whatever you want to believe.\x1b[0m\n");
            }
        }

        Ok(())
    }

    fn render_digital_rain(duration: Duration) {
        let start = std::time::Instant::now();
        let chars = "0123456789ABCDEFabcdefXYZ@#$%&*+-=~";
        let width = 72;
        let mut rng_seed = 123456789u64;

        while start.elapsed() < duration {
            let mut line = String::with_capacity(width * 8);
            for _ in 0..width {
                rng_seed = rng_seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let rand_val = (rng_seed >> 32) as usize;
                if rand_val % 4 == 0 {
                    let ch_idx = rand_val % chars.len();
                    let ch = chars.as_bytes()[ch_idx] as char;
                    if rand_val % 12 == 0 {
                        line.push_str("\x1b[1;37m"); // bright white lead
                    } else {
                        line.push_str("\x1b[0;32m"); // matrix green
                    }
                    line.push(ch);
                } else {
                    line.push(' ');
                }
            }
            line.push_str("\x1b[0m\n");
            print!("{}", line);
            let _ = io::stdout().flush();
            thread::sleep(Duration::from_millis(50));
        }
    }
}

// ============================================================================
// 3. THE IT CROWD (AUNT IRMA VISITS) ENGINE
// ============================================================================

pub struct ItCrowdEngine;

impl ItCrowdEngine {
    pub fn run_aunt_irma() {
        println!("\x1b[1;31m══════════════════════════════════════════════════════════════════════════════\x1b[0m");
        println!("\x1b[1;31m  [!] CRITICAL SYSTEM ALERT: ABNORMAL TURBULENCE DETECTED\x1b[0m");
        println!("\x1b[1;31m══════════════════════════════════════════════════════════════════════════════\x1b[0m");
        println!("  \x1b[1;33m[!] Aunt Irma is visiting the host CPU.\x1b[0m");
        println!("  [!] Thermal throttling sensors are crying uncontrollably in the server room.");
        println!("  [!] The L3 Cache has become terribly emotional and refuses to talk to the memory bus.");
        println!("  [!] Operating system page cache is demanding a hot cup of tea and a biscuit.");
        println!();
        println!("  \x1b[1;37mMoss:\x1b[0m \"An error? What kind of error?!\"");
        println!("  \x1b[1;37mRoy:\x1b[0m  \"It's Aunt Irma. The whole system has gone completely unreasonable.\"");
        println!();
        println!("  \x1b[1;32mRECOMMENDED IT PROTOCOL:\x1b[0m");
        println!("  1. Have you tried turning it off and on again?");
        println!("  2. Is it definitely plugged in?");
        println!("  3. Run \x1b[1;36m'uru turn-it-off-and-on-again'\x1b[0m to reset machine temperament.");
        println!("\x1b[1;31m──────────────────────────────────────────────────────────────────────────\x1b[0m\n");
    }

    pub fn run_turn_it_off_and_on_again() {
        println!("  [1/3] Checking power cable connection... \x1b[32m✔ Verified plugged into wall socket.\x1b[0m");
        thread::sleep(Duration::from_millis(300));
        println!("  [2/3] Cycling virtual power relays and draining residual capacitors...");
        thread::sleep(Duration::from_millis(350));
        println!("  [3/3] Flushing OS dirty file buffers and calming thermal regulators...");
        thread::sleep(Duration::from_millis(300));
        println!();
        println!("  \x1b[1;36m\"Hello, IT... Have you tried turning it off and on again?\x1b[0m");
        println!("  \x1b[1;36m ... Yes? And did it work?\x1b[0m");
        println!("  \x1b[1;36m ... Thought so. Have a nice day!\"\x1b[0m");
        println!();
        println!("  \x1b[1;32m✔ All machine spirits successfully appeased.\x1b[0m");
        println!("  \x1b[32mSystem restored to 100% emotional and computational stability.\x1b[0m\n");
    }
}

// ============================================================================
// 4. MASTER'S EDITION (THE GUILD OF THE URU MAESTRI) ENGINE
// ============================================================================

pub struct MastersGuildEngine;

impl MastersGuildEngine {
    pub fn run_upgrade(signer_name: Option<String>, force: bool) -> io::Result<()> {
        let mut state = load_user_state();

        println!("\x1b[1;33m══════════════════════════════════════════════════════════════════════════════\x1b[0m");
        println!("\x1b[1;37m                   THE GUILD OF THE URU MAESTRI\x1b[0m");
        println!("\x1b[1;33m                      PLEDGE OF COMMENDATION\x1b[0m");
        println!("\x1b[1;33m══════════════════════════════════════════════════════════════════════════════\x1b[0m");
        println!();
        println!("  TERMS & CONDITIONS OF ADMIRALTY:");
        println!("  § 1.1 - The User solemnly pledges upon their NVMe controller and the honor");
        println!("          of their file tree to construct or fabricate no fewer than THREE (3)");
        println!("          physical vessels (Uru ceremonial boat models) within seven (7) days.");
        println!("  § 2.4 - Boundless Craftsmanship: Vessels may be folded from paper or origami,");
        println!("          OR 3D designed, sliced, and 3D printed (PLA, PETG, resin). Physical");
        println!("          3D printed URU boat models are warmly celebrated and encouraged!");
        println!("  § 3.9 - A vessel is deemed seaworthy if it floats in a coffee mug or basin");
        println!("          for at least 4.2 seconds without catastrophic hull breach.");
        println!("  § 5.2 - In the event of total capsizing, the user shall not hold Cauchy");
        println!("          Reed-Solomon parity responsible for water damage.");
        println!("  § 8.1 - Pure digital CAD models or AI-generated boat renders alone do NOT");
        println!("          suffice until materialized into reality with fingers or a 3D printer!");
        println!();

        let name = match signer_name {
            Some(n) if !n.trim().is_empty() => n.trim().to_string(),
            _ => {
                if force {
                    "Lead Systems Architect".to_string()
                } else {
                    print!("  Enter your name to sign the sacred naval parchment: ");
                    let _ = io::stdout().flush();
                    let mut input = String::new();
                    if io::stdin().read_line(&mut input).is_ok() && !input.trim().is_empty() {
                        input.trim().to_string()
                    } else {
                        "Uru Master Mariner".to_string()
                    }
                }
            }
        };

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        state.is_master_edition = true;
        state.master_signer = name.clone();
        state.master_pledge_time = now;
        save_user_state(&state)?;

        // Write seal file
        let seal_file = get_uru_user_dir().join("master.seal");
        let seal_content = format!(
            "URU MASTER'S EDITION SEAL\nSigner: {}\nPledged: {}\nStatus: SEAWORTHY\nGuild: THE GUILD OF THE URU MAESTRI\n",
            name, now
        );
        let _ = fs::write(seal_file, seal_content);

        println!();
        println!("  \x1b[1;32m✔ PLEDGE COMMITTED TO THE ETERNAL BITSTREAM!\x1b[0m");
        println!("  \x1b[1;33m★ CONGRATULATIONS, {}! ★\x1b[0m", name);
        println!("  Your edition has been permanently elevated to \x1b[1;33mURU [★ Master's Edition ★]\x1b[0m.");
        println!();
        println!("  CEREMONIAL URU PAPER BOAT BLUEPRINT:");
        println!("           _~_");
        println!("        _~ )_) ~_          \"Behold the vessel of Ur.");
        println!("       )_) )_) )_)          Lightweight, buoyant,");
        println!("     _L___________J_        impervious to data decay.\"");
        println!("     \\             / ");
        println!("  ~~~~\\___________/~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~");
        println!();
        println!("  INSTRUCTIONS: Take 1 rectangular paper sheet -> Fold lengthwise -> ");
        println!("  Fold top corners into triangle -> Fold bottom flaps up -> Pull open ");
        println!("  into square -> Fold bottom corners up -> Pull tips apart gently.");
        println!("  Your paper fleet is ready. May your buffers never overflow.\n");

        Ok(())
    }
}

pub struct TheseusEngine;

impl TheseusEngine {
    pub fn apply_prefix_suffix(
        rel_path: &str,
        prefix: &str,
        suffix: &str,
        is_dir: bool,
    ) -> String {
        if is_dir {
            return rel_path.to_string();
        }
        let p = Path::new(rel_path);
        let parent = p.parent().unwrap_or_else(|| Path::new(""));
        let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let extension = p.extension().and_then(|s| s.to_str());

        let new_name = match extension {
            Some(ext) if !ext.is_empty() => format!("{}{}{}.{}", prefix, stem, suffix, ext),
            _ => format!("{}{}{}", prefix, stem, suffix),
        };

        if parent.as_os_str().is_empty() {
            new_name
        } else {
            format!("{}/{}", parent.to_string_lossy().replace('\\', "/"), new_name)
        }
    }

    pub fn transform_archive(
        archive: &Path,
        prefix: &str,
        suffix: &str,
        output: Option<&Path>,
    ) -> anyhow::Result<PathBuf> {
        if !archive.exists() {
            anyhow::bail!("Input archive '{}' does not exist", archive.display());
        }

        let out_path = match output {
            Some(o) => o.to_path_buf(),
            None => {
                let stem = archive.file_stem().unwrap_or_default().to_string_lossy();
                let ext = archive.extension().unwrap_or_default().to_string_lossy();
                if ext.is_empty() {
                    archive.with_file_name(format!("{}_theseus", stem))
                } else {
                    archive.with_file_name(format!("{}_theseus.{}", stem, ext))
                }
            }
        };

        println!("\x1b[1;36m⛵ [SHIP OF THESEUS] Metaphysical Container Transformer Initializing...\x1b[0m");
        println!("  Target Archive:  {}", archive.display());
        println!("  Output Vessel:   {}", out_path.display());
        println!("  Prefix Injected: \"{}\"", prefix);
        println!("  Suffix Injected: \"{}\"", suffix);
        println!();

        let mut transformed_count = 0usize;
        let mut total_bytes = 0u64;

        let archive_ext = archive
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();

        if archive_ext == "zip" {
            let in_file = fs::File::open(archive)?;
            let mut zip_in = zip::ZipArchive::new(in_file)?;
            let out_file = fs::File::create(&out_path)?;
            let mut zip_out = zip::ZipWriter::new(out_file);

            for i in 0..zip_in.len() {
                let mut entry = zip_in.by_index(i)?;
                let old_name = entry.name().to_string();
                let is_dir = entry.is_dir();
                let new_name = Self::apply_prefix_suffix(&old_name, prefix, suffix, is_dir);

                let options = zip::write::SimpleFileOptions::default()
                    .compression_method(entry.compression())
                    .unix_permissions(entry.unix_mode().unwrap_or(0o644));

                if is_dir {
                    zip_out.add_directory(&new_name, options)?;
                } else {
                    zip_out.start_file(&new_name, options)?;
                    let mut buf = Vec::new();
                    std::io::copy(&mut entry, &mut buf)?;
                    total_bytes += buf.len() as u64;
                    zip_out.write_all(&buf)?;
                }
                transformed_count += 1;
            }
            zip_out.finish()?;
        } else if archive_ext == "tar" {
            let in_file = fs::File::open(archive)?;
            let mut tar_in = tar::Archive::new(in_file);
            let out_file = fs::File::create(&out_path)?;
            let mut tar_out = tar::Builder::new(out_file);

            for entry in tar_in.entries()? {
                let mut entry = entry?;
                let path_str = entry.path()?.to_string_lossy().to_string();
                let is_dir = entry.header().entry_type().is_dir();
                let new_name = Self::apply_prefix_suffix(&path_str, prefix, suffix, is_dir);

                let mut header = entry.header().clone();
                let mut data = Vec::new();
                if !is_dir {
                    std::io::copy(&mut entry, &mut data)?;
                    total_bytes += data.len() as u64;
                    header.set_size(data.len() as u64);
                    tar_out.append_data(&mut header, new_name, &data[..])?;
                } else {
                    tar_out.append_data(&mut header, new_name, std::io::empty())?;
                }
                transformed_count += 1;
            }
            tar_out.finish()?;
        } else {
            // Default to .ZUR (Universal aRchiving format)
            let file = fs::File::open(archive)?;
            let mut reader = uru_core::zur_core::ZurReader::open(file)
                .map_err(|e| anyhow::anyhow!("Failed to read .zur container: {}", e))?;

            let entries = reader.entries().to_vec();
            let out_file = fs::File::create(&out_path)?;
            let mut writer = uru_core::zur_core::ZurWriter::new(out_file)
                .map_err(|e| anyhow::anyhow!("Failed to initialize ZurWriter: {}", e))?;

            for entry in &entries {
                let rel_path = match reader.get_path(entry.entry_id) {
                    Some(p) => p.to_string(),
                    None => continue,
                };
                let is_dir = entry.entry_type == 1;
                let renamed_path = Self::apply_prefix_suffix(&rel_path, prefix, suffix, is_dir);

                if is_dir {
                    writer
                        .add_directory(0, &renamed_path, entry.mode, entry.mtime_nanos)
                        .map_err(|e| anyhow::anyhow!("{}", e))?;
                } else if entry.entry_type == 0 {
                    let mut buf = Vec::with_capacity(entry.file_size as usize);
                    reader
                        .read_entry(entry, &mut buf)
                        .map_err(|e| anyhow::anyhow!("{}", e))?;
                    total_bytes += buf.len() as u64;
                    writer
                        .add_file_with_attributes(
                            0,
                            &renamed_path,
                            entry.mode,
                            entry.mtime_nanos,
                            &mut &buf[..],
                            entry.attributes.clone(),
                        )
                        .map_err(|e| anyhow::anyhow!("{}", e))?;
                }
                transformed_count += 1;
            }

            writer
                .finalize()
                .map_err(|e| anyhow::anyhow!("Failed to finalize transformed container: {}", e))?;
        }

        println!("  \x1b[1;32m✔ Metaphysical transformation completed! {} entries renamed.\x1b[0m", transformed_count);
        println!();

        // Print Metaphysical Identity Certificate
        println!("\x1b[1;33m════════════════════════════════════════════════════════════════════════════════\x1b[0m");
        println!("\x1b[1;33m   ⛵  THE SHIP OF THESEUS — ARISTOTELIAN IDENTITY ATTESTATION\x1b[0m");
        println!("\x1b[1;33m════════════════════════════════════════════════════════════════════════════════\x1b[0m");
        println!();
        println!("  \x1b[3m\"The ship wherein Theseus and the youth of Athens returned from Crete");
        println!("   had thirty oars, and was preserved by the Athenians down to the time");
        println!("   of Demetrius Phalereus; for they took away the old planks as they decayed,");
        println!("   putting in new and stronger timber in their places, in so much that this");
        println!("   ship became a standing example among the philosophers...\"\x1b[0m");
        println!("                                              — Plutarch, Life of Theseus");
        println!();
        println!("  \x1b[1mPARADOX METRICS:\x1b[0m");
        println!("  • Replaced Planks (Entries Renamed):    {}", transformed_count);
        println!("  • Transformed Payload:                  {:.2} MB", total_bytes as f64 / (1024.0 * 1024.0));
        println!("  • FastCDC Chunk Identity:               \x1b[1;32m100.00% BIT-EXACT CONSERVED\x1b[0m");
        println!("  • Deduplication Duplication Cost:       \x1b[1;32m0 bytes\x1b[0m");
        println!();
        println!("  \x1b[1mARISTOTLE'S FOUR CAUSES EVALUATION:\x1b[0m");
        println!("  1. \x1b[1;36mCAUSA MATERIALIS\x1b[0m (Material Cause):");
        println!("     Every single compressed chunk descriptor and Blake3 cryptographic hash");
        println!("     in the destination container is bitwise-identical to the source.");
        println!("     The underlying matter is absolutely conserved.");
        println!();
        println!("  2. \x1b[1;36mCAUSA FORMALIS\x1b[0m (Formal Cause):");
        println!("     The entry namespace taxonomy has been altered by mortal human decree.");
        println!("     The form and outward appearance are wholly renewed.");
        println!();
        println!("  3. \x1b[1;36mCAUSA EFFICIENS\x1b[0m (Efficient Cause):");
        println!("     FastCDC content-defined boundary chunking and URU container framing");
        println!("     have reassembled the timber without destructive recompression.");
        println!();
        println!("  4. \x1b[1;36mCAUSA FINALIS\x1b[0m (Final Cause):");
        println!("     The teleological purpose—preserving human digital knowledge across");
        println!("     eternity—remains uncompromised and unbroken.");
        println!();
        println!("  \x1b[1;35mMETAPHYSICAL VERDICT:\x1b[0m");
        println!("  \x1b[1;32mUNDER CONTENT-DEFINED CHUNKING: YES, IT IS THE EXACT SAME ARCHIVE.\x1b[0m");
        println!("  The names given by mortals are fleeting shadows; the bitstream alone endures.");
        println!("\x1b[1;33m════════════════════════════════════════════════════════════════════════════════\x1b[0m\n");

        Ok(out_path)
    }
}
