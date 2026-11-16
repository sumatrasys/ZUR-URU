// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use crate::{HardwareTopology, UruEngine};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Calculates normalized Shannon Entropy (0.0 to 1.0) over a slice of bytes
pub fn calculate_shannon_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let mut counts = [0usize; 256];
    for &b in data {
        counts[b as usize] += 1;
    }
    let len_f = data.len() as f64;
    let mut entropy = 0.0;
    for &c in &counts {
        if c > 0 {
            let p = c as f64 / len_f;
            entropy -= p * p.log2();
        }
    }
    entropy / 8.0
}

/// Renders a 20-character ASCII representation of normalized entropy (0.0 to 1.0)
pub fn render_entropy_blocks(normalized_entropy: f64) -> String {
    let filled_count = ((normalized_entropy * 20.0).round() as usize).min(20);
    let mut s = String::new();
    for _ in 0..filled_count {
        s.push('■');
    }
    for _ in filled_count..20 {
        s.push('□');
    }
    s
}

/// Runs the interactive local Cockpit & GUI HTTP server
pub fn run_cockpit_server(
    port: u16,
    initial_archive: Option<PathBuf>,
) -> Result<(), anyhow::Error> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let url = format!("http://127.0.0.1:{}", port);

    println!("{}", crate::get_uru_cli_banner());
    println!("╔═════════════════════════════════════════════════════════════════════════════╗");
    println!("║                 URU INTERACTIVE DESKTOP & COCKPIT GUI                       ║");
    println!("╚═════════════════════════════════════════════════════════════════════════════╝");
    println!("Brought to you by Sumatra Singularity (https://github.com/sumatrasys)\n");
    println!("  ✔ Cockpit Server active at: \x1b[1;36m{}\x1b[0m", url);
    println!("  ✔ Press Ctrl+C in terminal to stop server\n");

    open_browser(&url);

    let initial_path = Arc::new(initial_archive.map(|p| p.to_string_lossy().to_string()));

    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            let initial_ref = initial_path.clone();
            std::thread::spawn(move || {
                let _ = handle_client(stream, initial_ref);
            });
        }
    }

    Ok(())
}

pub fn open_browser(url: &str) {
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn handle_client(
    mut stream: TcpStream,
    initial_archive: Arc<Option<String>>,
) -> Result<(), std::io::Error> {
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;

    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 2 {
        return Ok(());
    }

    let method = parts[0];
    let uri = parts[1];

    if method == "GET" || method == "HEAD" {
        if uri == "/" || uri == "/index.html" {
            let html = render_cockpit_html();
            send_response(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                html.as_bytes(),
            )?;
        } else if uri.starts_with("/api/initial") {
            let resp = serde_json::json!({
                "archive": *initial_archive
            });
            send_json(&mut stream, &resp)?;
        } else if uri.starts_with("/api/hardware") {
            let topo = HardwareTopology::probe();
            send_json(&mut stream, &topo)?;
        } else if uri.starts_with("/api/inspect") {
            let target_path = parse_query_param(uri, "path");
            match target_path {
                Some(ref p) if !p.is_empty() => {
                    let path = Path::new(p);
                    let entries = UruEngine::list(path).unwrap_or_default();
                    let app_id = UruEngine::read_app_identity(path).unwrap_or(None);
                    let meta = std::fs::metadata(path).ok();
                    let resp = serde_json::json!({
                        "path": p,
                        "size_bytes": meta.as_ref().map(|m| m.len()).unwrap_or(0),
                        "entries": entries,
                        "app_identity": app_id,
                    });
                    send_json(&mut stream, &resp)?;
                }
                _ => {
                    send_json(
                        &mut stream,
                        &serde_json::json!({ "error": "Missing or empty 'path' parameter" }),
                    )?;
                }
            }
        } else if uri.starts_with("/api/cbom") {
            let target_path = parse_query_param(uri, "path");
            match target_path {
                Some(ref p) if !p.is_empty() => {
                    let path = Path::new(p);
                    if let Ok(file) = std::fs::File::open(path) {
                        if let Ok(mut reader) = zur_core::ZurReader::open(file) {
                            if let Ok(cbom) = reader.cbom() {
                                send_json(&mut stream, &cbom)?;
                                return Ok(());
                            }
                        }
                    }
                    send_json(
                        &mut stream,
                        &serde_json::json!({ "error": "Not a valid .zur container or CBOM unavailable" }),
                    )?;
                }
                _ => {
                    send_json(
                        &mut stream,
                        &serde_json::json!({ "error": "Missing path parameter" }),
                    )?;
                }
            }
        } else if uri.starts_with("/api/entropy") {
            let target_path = parse_query_param(uri, "path");
            match target_path {
                Some(ref p) if !p.is_empty() => {
                    let path = Path::new(p);
                    if let Ok(mut f) = std::fs::File::open(path) {
                        let total_size = f.metadata().map(|m| m.len()).unwrap_or(0);
                        let mut pages = Vec::new();
                        let mut buf = [0u8; 4096];
                        let mut offset: u64 = 0;
                        let mut idx = 0;

                        // Sample up to 64 pages across the file
                        while let Ok(n) = f.read(&mut buf) {
                            if n == 0 || idx >= 64 {
                                break;
                            }
                            let ent = calculate_shannon_entropy(&buf[..n]);
                            pages.push(serde_json::json!({
                                "index": idx,
                                "offset": offset,
                                "length": n,
                                "entropy": (ent * 1000.0).round() / 1000.0,
                            }));
                            offset += n as u64;
                            idx += 1;
                        }

                        let resp = serde_json::json!({
                            "path": p,
                            "total_size": total_size,
                            "pages": pages,
                        });
                        send_json(&mut stream, &resp)?;
                    } else {
                        send_json(
                            &mut stream,
                            &serde_json::json!({ "error": "Cannot open target file" }),
                        )?;
                    }
                }
                _ => {
                    send_json(
                        &mut stream,
                        &serde_json::json!({ "error": "Missing path parameter" }),
                    )?;
                }
            }
        } else {
            send_response(
                &mut stream,
                "404 Not Found",
                "text/plain",
                b"Endpoint Not Found",
            )?;
        }
    } else {
        send_response(
            &mut stream,
            "405 Method Not Allowed",
            "text/plain",
            b"Method Not Allowed",
        )?;
    }

    Ok(())
}

fn parse_query_param(uri: &str, key: &str) -> Option<String> {
    let query_start = uri.find('?')?;
    let query = &uri[query_start + 1..];
    for pair in query.split('&') {
        let mut kv = pair.split('=');
        if let (Some(k), Some(v)) = (kv.next(), kv.next()) {
            if k == key {
                return url_decode(v);
            }
        }
    }
    None
}

fn url_decode(s: &str) -> Option<String> {
    let mut bytes = Vec::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '%' {
            let hex: String = chars.by_ref().take(2).collect();
            if hex.len() == 2 {
                if let Ok(b) = u8::from_str_radix(&hex, 16) {
                    bytes.push(b);
                    continue;
                }
            }
            return None;
        } else if c == '+' {
            bytes.push(b' ');
        } else {
            bytes.push(c as u8);
        }
    }
    String::from_utf8(bytes).ok()
}

fn send_json<T: serde::Serialize>(stream: &mut TcpStream, value: &T) -> Result<(), std::io::Error> {
    let bytes = serde_json::to_vec_pretty(value)?;
    send_response(stream, "200 OK", "application/json", &bytes)
}

fn send_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) -> Result<(), std::io::Error> {
    let header = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
        status,
        content_type,
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()?;
    Ok(())
}

pub fn render_cockpit_html() -> String {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>URU Cockpit — Systems Archiving & Telemetry</title>
    <style>
        :root {
            --bg-base: #090d16;
            --bg-surface: rgba(18, 24, 38, 0.85);
            --bg-card: rgba(26, 34, 53, 0.6);
            --border-dim: rgba(255, 255, 255, 0.08);
            --border-glow: rgba(34, 211, 238, 0.3);
            --cyan: #22d3ee;
            --cyan-glow: rgba(34, 211, 238, 0.2);
            --violet: #a855f7;
            --emerald: #34d399;
            --amber: #fbbf24;
            --rose: #fb7185;
            --text-main: #f1f5f9;
            --text-muted: #94a3b8;
            --font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
            --font-mono: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", monospace;
        }

        * {
            box-sizing: border-box;
            margin: 0;
            padding: 0;
        }

        body {
            background-color: var(--bg-base);
            background-image: 
                radial-gradient(at 0% 0%, rgba(34, 211, 238, 0.08) 0px, transparent 50%),
                radial-gradient(at 100% 100%, rgba(168, 85, 247, 0.08) 0px, transparent 50%);
            color: var(--text-main);
            font-family: var(--font-family);
            min-height: 100vh;
            display: flex;
            flex-direction: column;
        }

        header {
            background: var(--bg-surface);
            backdrop-filter: blur(16px);
            border-bottom: 1px solid var(--border-dim);
            padding: 1rem 2rem;
            display: flex;
            align-items: center;
            justify-content: space-between;
            position: sticky;
            top: 0;
            z-index: 100;
        }

        .brand-cluster {
            display: flex;
            align-items: center;
            gap: 1rem;
        }

        .logo-badge {
            background: linear-gradient(135deg, var(--cyan), var(--violet));
            color: #000;
            font-weight: 900;
            font-size: 1.1rem;
            padding: 0.35rem 0.75rem;
            border-radius: 8px;
            letter-spacing: 1px;
            box-shadow: 0 0 15px var(--cyan-glow);
        }

        .brand-title {
            font-size: 1.25rem;
            font-weight: 700;
            letter-spacing: -0.5px;
        }

        .brand-subtitle {
            font-size: 0.8rem;
            color: var(--text-muted);
            font-family: var(--font-mono);
        }

        .header-actions {
            display: flex;
            align-items: center;
            gap: 1rem;
        }

        .live-tag {
            display: inline-flex;
            align-items: center;
            gap: 0.4rem;
            background: rgba(52, 211, 153, 0.1);
            color: var(--emerald);
            border: 1px solid rgba(52, 211, 153, 0.3);
            border-radius: 9999px;
            padding: 0.25rem 0.75rem;
            font-size: 0.75rem;
            font-weight: 600;
            font-family: var(--font-mono);
        }

        .live-dot {
            width: 8px;
            height: 8px;
            background: var(--emerald);
            border-radius: 50%;
            box-shadow: 0 0 8px var(--emerald);
            animation: pulse 2s infinite;
        }

        @keyframes pulse {
            0%, 100% { opacity: 1; transform: scale(1); }
            50% { opacity: 0.4; transform: scale(0.85); }
        }

        main {
            flex: 1;
            padding: 2rem;
            max-width: 1400px;
            margin: 0 auto;
            width: 100%;
            display: flex;
            flex-direction: column;
            gap: 2rem;
        }

        .hud-grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
            gap: 1.25rem;
        }

        .hud-card {
            background: var(--bg-card);
            border: 1px solid var(--border-dim);
            backdrop-filter: blur(12px);
            border-radius: 14px;
            padding: 1.25rem;
            display: flex;
            flex-direction: column;
            gap: 0.75rem;
            transition: border-color 0.2s, box-shadow 0.2s;
        }

        .hud-card:hover {
            border-color: var(--border-glow);
            box-shadow: 0 8px 24px rgba(0, 0, 0, 0.3);
        }

        .card-label {
            font-size: 0.8rem;
            color: var(--text-muted);
            text-transform: uppercase;
            font-weight: 600;
            letter-spacing: 0.5px;
            display: flex;
            align-items: center;
            justify-content: space-between;
        }

        .card-value {
            font-size: 1.8rem;
            font-weight: 700;
            font-family: var(--font-mono);
            color: var(--cyan);
        }

        .card-detail {
            font-size: 0.85rem;
            color: var(--text-muted);
        }

        .panel {
            background: var(--bg-surface);
            border: 1px solid var(--border-dim);
            border-radius: 16px;
            padding: 1.5rem;
            display: flex;
            flex-direction: column;
            gap: 1.25rem;
        }

        .panel-header {
            display: flex;
            align-items: center;
            justify-content: space-between;
            padding-bottom: 0.75rem;
            border-bottom: 1px solid var(--border-dim);
        }

        .panel-title {
            font-size: 1.1rem;
            font-weight: 700;
            display: flex;
            align-items: center;
            gap: 0.5rem;
        }

        .path-input-group {
            display: flex;
            gap: 0.75rem;
            margin-top: 0.5rem;
        }

        .input-text {
            flex: 1;
            background: rgba(0, 0, 0, 0.4);
            border: 1px solid var(--border-dim);
            border-radius: 8px;
            padding: 0.75rem 1rem;
            color: #fff;
            font-family: var(--font-mono);
            font-size: 0.9rem;
            outline: none;
            transition: border-color 0.2s;
        }

        .input-text:focus {
            border-color: var(--cyan);
        }

        .btn {
            background: linear-gradient(135deg, var(--cyan), #0284c7);
            color: #000;
            font-weight: 700;
            border: none;
            border-radius: 8px;
            padding: 0.75rem 1.5rem;
            cursor: pointer;
            font-size: 0.9rem;
            transition: transform 0.1s, opacity 0.2s;
        }

        .btn:hover {
            opacity: 0.9;
        }

        .btn:active {
            transform: scale(0.98);
        }

        .heatmap-grid {
            display: grid;
            grid-template-columns: repeat(auto-fill, minmax(28px, 1fr));
            gap: 4px;
            padding: 1rem;
            background: rgba(0, 0, 0, 0.3);
            border-radius: 10px;
            border: 1px solid var(--border-dim);
            max-height: 280px;
            overflow-y: auto;
        }

        .heatmap-cell {
            aspect-ratio: 1;
            border-radius: 4px;
            background: #1e293b;
            cursor: pointer;
            transition: transform 0.1s, box-shadow 0.1s;
            position: relative;
        }

        .heatmap-cell:hover {
            transform: scale(1.3);
            z-index: 10;
            box-shadow: 0 0 10px rgba(255, 255, 255, 0.5);
        }

        .legend-row {
            display: flex;
            align-items: center;
            gap: 1.5rem;
            font-size: 0.8rem;
            color: var(--text-muted);
            margin-top: 0.5rem;
            flex-wrap: wrap;
        }

        .legend-item {
            display: flex;
            align-items: center;
            gap: 0.4rem;
        }

        .legend-box {
            width: 14px;
            height: 14px;
            border-radius: 3px;
        }

        table {
            width: 100%;
            border-collapse: collapse;
            font-size: 0.9rem;
            text-align: left;
        }

        th {
            color: var(--text-muted);
            padding: 0.75rem 1rem;
            border-bottom: 1px solid var(--border-dim);
            font-weight: 600;
        }

        td {
            padding: 0.75rem 1rem;
            border-bottom: 1px solid rgba(255, 255, 255, 0.04);
            font-family: var(--font-mono);
        }

        tr:hover td {
            background: rgba(255, 255, 255, 0.02);
        }

        .brand-badge {
            display: inline-block;
            background: rgba(168, 85, 247, 0.15);
            color: var(--violet);
            border: 1px solid rgba(168, 85, 247, 0.3);
            border-radius: 6px;
            padding: 0.2rem 0.5rem;
            font-size: 0.8rem;
            font-weight: 600;
        }

        footer {
            text-align: center;
            padding: 1.5rem;
            color: var(--text-muted);
            font-size: 0.8rem;
            border-top: 1px solid var(--border-dim);
        }

        footer a {
            color: var(--cyan);
            text-decoration: none;
        }
    </style>
</head>
<body>
    <header>
        <div class="brand-cluster">
            <div class="logo-badge">ZUR</div>
            <div>
                <div class="brand-title">URU Systems Cockpit</div>
                <div class="brand-subtitle">Universal Archiving & Telemetry Engine</div>
            </div>
        </div>
        <div class="header-actions">
            <div class="live-tag">
                <span class="live-dot"></span>
                <span>SILICON MESH ACTIVE</span>
            </div>
        </div>
    </header>

    <main>
        <!-- Silicon Hardware HUD -->
        <section class="hud-grid" id="hud-cards">
            <div class="hud-card">
                <div class="card-label">Logical CPU Cores <span>CPU</span></div>
                <div class="card-value" id="hud-cores">--</div>
                <div class="card-detail" id="hud-simd">Detecting SIMD capabilities...</div>
            </div>
            <div class="hud-card">
                <div class="card-label">Available System RAM <span>MEMORY</span></div>
                <div class="card-value" id="hud-ram">-- GB</div>
                <div class="card-detail">Dynamic Memory Governor Guard Active</div>
            </div>
            <div class="hud-card">
                <div class="card-label">GPU Accelerators <span>COMPUTE</span></div>
                <div class="card-value" id="hud-gpu" style="font-size: 1.3rem;">--</div>
                <div class="card-detail">Hardware-Saturating Multi-Threading</div>
            </div>
            <div class="hud-card">
                <div class="card-label">OS Architecture <span>KERNEL</span></div>
                <div class="card-value" id="hud-arch" style="font-size: 1.3rem;">--</div>
                <div class="card-detail">Safe-by-default zero-trust envelope</div>
            </div>
        </section>

        <!-- Archive Inspector & Dropzone -->
        <section class="panel">
            <div class="panel-header">
                <div class="panel-title">📦 Container & Archive Inspector</div>
                <div id="brand-tag"></div>
            </div>
            <div>Enter absolute or relative path to any archive file (<code>.zur</code>, <code>.zip</code>, <code>.tar.zst</code>, or custom brand extension):</div>
            <div class="path-input-group">
                <input type="text" id="target-path" class="input-text" placeholder="e.g. /home/user/archive.zur or /path/to/game.gpk">
                <button class="btn" onclick="inspectArchive()">Inspect Archive</button>
            </div>
            <div id="inspector-output" style="display: none; margin-top: 1rem;">
                <div style="margin-bottom: 0.5rem; font-family: var(--font-mono); color: var(--text-muted);" id="inspector-summary"></div>
                <table>
                    <thead>
                        <tr>
                            <th>Size</th>
                            <th>Type</th>
                            <th>Entry Name</th>
                        </tr>
                    </thead>
                    <tbody id="entries-tbody"></tbody>
                </table>
            </div>
        </section>

        <!-- Shannon Entropy Heatmap -->
        <section class="panel">
            <div class="panel-header">
                <div class="panel-title">🧬 Zoomable Shannon Entropy Heatmap</div>
                <div style="font-family: var(--font-mono); font-size: 0.85rem; color: var(--text-muted);" id="entropy-stats">4 KiB Sampling Window</div>
            </div>
            <div class="heatmap-grid" id="heatmap-container">
                <div style="grid-column: 1/-1; text-align: center; color: var(--text-muted); padding: 2rem;">
                    Load an archive in the inspector above to visualize byte entropy distribution.
                </div>
            </div>
            <div class="legend-row">
                <div class="legend-item"><div class="legend-box" style="background: #10b981;"></div> Low (0.0 - 0.4: Sparse / Redundant)</div>
                <div class="legend-item"><div class="legend-box" style="background: #0284c7;"></div> Medium (0.4 - 0.7: Text / Binaries)</div>
                <div class="legend-item"><div class="legend-box" style="background: #f59e0b;"></div> High (0.7 - 0.85: Structured / Dense)</div>
                <div class="legend-item"><div class="legend-box" style="background: #a855f7;"></div> Max (0.85 - 1.0: Compressed / Encrypted)</div>
            </div>
        </section>
    </main>

    <footer>
        Project Architect: <a href="https://github.com/saleesh4u" target="_blank">Saleesh (github.com/saleesh4u)</a> — URU - Universal aRchiving Utility
    </footer>

    <script>
        async function fetchHardware() {
            try {
                const res = await fetch('/api/hardware');
                const data = await res.json();
                document.getElementById('hud-cores').textContent = data.logical_cores || 'N/A';
                document.getElementById('hud-simd').textContent = data.simd_extensions?.join(', ') || 'Standard SIMD Baseline';
                const availGb = (data.available_ram_bytes / (1024 * 1024 * 1024)).toFixed(2);
                document.getElementById('hud-ram').textContent = `${availGb} GB`;
                document.getElementById('hud-gpu').textContent = data.gpu_detected || 'Host CPU Direct';
                document.getElementById('hud-arch').textContent = `${data.os} (${data.arch})`;
            } catch (e) {
                console.error("Hardware probe failed:", e);
            }
        }

        async function checkInitial() {
            try {
                const res = await fetch('/api/initial');
                const data = await res.json();
                if (data.archive) {
                    document.getElementById('target-path').value = data.archive;
                    inspectArchive();
                }
            } catch (e) {}
        }

        async function inspectArchive() {
            const p = document.getElementById('target-path').value.trim();
            if (!p) return;

            try {
                const [inspectRes, entropyRes] = await Promise.all([
                    fetch(`/api/inspect?path=${encodeURIComponent(p)}`),
                    fetch(`/api/entropy?path=${encodeURIComponent(p)}`)
                ]);
                const inspectData = await inspectRes.json();
                const entropyData = await entropyRes.json();

                renderInspector(inspectData);
                renderEntropy(entropyData);
            } catch (e) {
                alert("Failed to inspect file: " + e.message);
            }
        }

        function renderInspector(data) {
            if (data.error) {
                alert(data.error);
                return;
            }
            document.getElementById('inspector-output').style.display = 'block';
            const mb = (data.size_bytes / (1024 * 1024)).toFixed(2);
            document.getElementById('inspector-summary').textContent = `Total Size: ${mb} MB (${data.size_bytes} bytes) | Entries: ${data.entries.length}`;

            const brandTag = document.getElementById('brand-tag');
            if (data.app_identity) {
                const id = data.app_identity;
                brandTag.innerHTML = `<span class="brand-badge">Brand: ${id.brand} [Extension: .${id.preferred_extension}]</span>`;
            } else {
                brandTag.innerHTML = '';
            }

            const tbody = document.getElementById('entries-tbody');
            tbody.innerHTML = '';
            data.entries.forEach(e => {
                const tr = document.createElement('tr');
                tr.innerHTML = `
                    <td>${e.uncompressed_size} B</td>
                    <td><span style="color: ${e.is_dir ? 'var(--cyan)' : 'var(--text-muted)'}">${e.is_dir ? 'DIR' : 'FILE'}</span></td>
                    <td>${e.name}</td>
                `;
                tbody.appendChild(tr);
            });
        }

        function renderEntropy(data) {
            const container = document.getElementById('heatmap-container');
            container.innerHTML = '';

            if (data.error || !data.pages || data.pages.length === 0) {
                container.innerHTML = '<div style="grid-column: 1/-1; text-align: center; color: var(--text-muted); padding: 1rem;">No entropy data available.</div>';
                return;
            }

            document.getElementById('entropy-stats').textContent = `${data.pages.length} sample pages inspected`;

            data.pages.forEach(pg => {
                const cell = document.createElement('div');
                cell.className = 'heatmap-cell';
                const ent = pg.entropy;

                let color = '#10b981';
                if (ent > 0.85) {
                    color = '#a855f7';
                } else if (ent > 0.70) {
                    color = '#f59e0b';
                } else if (ent > 0.40) {
                    color = '#0284c7';
                }

                cell.style.backgroundColor = color;
                cell.title = `Page ${pg.index} (Offset: 0x${pg.offset.toString(16)})\nEntropy: ${ent} / 1.0\nBlock Size: ${pg.length} bytes`;
                container.appendChild(cell);
            });
        }

        fetchHardware();
        checkInitial();
    </script>
</body>
</html>
"#
    .to_string()
}
