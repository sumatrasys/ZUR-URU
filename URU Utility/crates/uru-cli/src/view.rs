// Project Architect: Saleesh (https://github.com/saleesh4u)
// Contact: https://github.com/saleesh4u

use flate2::read::ZlibDecoder;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use uru_core::ArchiveFormat;

/// Entry point for Universal In-Terminal QuickLook.
pub fn run_quicklook(
    target: &Path,
    entry_in_archive: Option<&str>,
    max_lines: usize,
    max_cols: usize,
) -> anyhow::Result<()> {
    let (data, file_name) = if let Some(inner_path) = entry_in_archive {
        println!(
            "🔍 [URU QUICKLOOK] Reading '{}' from archive '{}'...",
            inner_path,
            target.display()
        );
        let bytes = read_entry_from_archive(target, inner_path)?;
        (bytes, inner_path.to_string())
    } else if is_archive(target) {
        // If target is an archive and no inner entry was specified, list or view first file
        let entries = list_archive_entries(target)?;
        if entries.is_empty() {
            println!("Archive is empty: {}", target.display());
            return Ok(());
        }
        println!(
            "📦 Archive '{}' contains {} file(s):",
            target.display(),
            entries.len()
        );
        for (idx, e) in entries.iter().take(15).enumerate() {
            println!("  [{:2}] {}", idx + 1, e);
        }
        if entries.len() > 15 {
            println!(
                "  ... and {} more entries. Specify entry: `uru view {} <entry>`",
                entries.len() - 15,
                target.display()
            );
        }
        let first = &entries[0];
        println!("\nPreviewing first entry: '{}' ...\n", first);
        let bytes = read_entry_from_archive(target, first)?;
        (bytes, first.clone())
    } else {
        println!(
            "🔍 [URU QUICKLOOK] Inspecting local file '{}'...",
            target.display()
        );
        let bytes = std::fs::read(target)?;
        let name = target
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        (bytes, name)
    };

    render_quicklook(&file_name, &data, max_lines, max_cols);
    Ok(())
}

fn is_archive(path: &Path) -> bool {
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "zur" | "zip" | "tar" | "gz" | "zst" | "7z" | "rar"
    )
}

fn list_archive_entries(path: &Path) -> anyhow::Result<Vec<String>> {
    let format = uru_core::UruEngine::detect_format(path)
        .map_err(|e| anyhow::anyhow!("Format error: {}", e))?;

    match format {
        ArchiveFormat::Zur => {
            let file = File::open(path)?;
            let reader = uru_core::zur_core::ZurReader::open(file)
                .map_err(|e| anyhow::anyhow!("Zur error: {}", e))?;
            let mut list = Vec::new();
            for entry in reader.entries() {
                if entry.entry_type == 0 {
                    if let Some(p) = reader.get_path(entry.entry_id) {
                        list.push(p.to_string());
                    }
                }
            }
            Ok(list)
        }
        ArchiveFormat::Zip => {
            let file = File::open(path)?;
            let mut zip = zip::ZipArchive::new(file)?;
            let mut list = Vec::new();
            for i in 0..zip.len() {
                let file = zip.by_index(i)?;
                if file.is_file() {
                    list.push(file.name().to_string());
                }
            }
            Ok(list)
        }
        _ => {
            let entries = uru_core::UruEngine::list(path)
                .map_err(|e| anyhow::anyhow!("List error: {}", e))?;
            Ok(entries
                .into_iter()
                .filter(|e| !e.is_dir)
                .map(|e| e.name)
                .collect())
        }
    }
}

fn read_entry_from_archive(archive_path: &Path, inner_path: &str) -> anyhow::Result<Vec<u8>> {
    let format = uru_core::UruEngine::detect_format(archive_path)
        .map_err(|e| anyhow::anyhow!("Format error: {}", e))?;

    match format {
        ArchiveFormat::Zur => {
            let file = File::open(archive_path)?;
            let mut reader = uru_core::zur_core::ZurReader::open(file)
                .map_err(|e| anyhow::anyhow!("Zur reader error: {}", e))?;

            let mut target_id = None;
            for entry in reader.entries() {
                if let Some(p) = reader.get_path(entry.entry_id) {
                    if p == inner_path || p.ends_with(inner_path) {
                        target_id = Some(entry.entry_id);
                        break;
                    }
                }
            }

            let entry_id = target_id
                .ok_or_else(|| anyhow::anyhow!("Entry '{}' not found in archive", inner_path))?;
            let entry = reader
                .entries()
                .iter()
                .find(|e| e.entry_id == entry_id)
                .unwrap()
                .clone();
            let mut buf = Vec::new();
            reader
                .read_entry(&entry, &mut buf)
                .map_err(|e| anyhow::anyhow!("Failed to decompress entry: {}", e))?;
            Ok(buf)
        }
        ArchiveFormat::Zip => {
            let file = File::open(archive_path)?;
            let mut zip = zip::ZipArchive::new(file)?;
            let mut matched_index = None;
            for i in 0..zip.len() {
                if let Ok(f) = zip.by_index(i) {
                    if f.name() == inner_path || f.name().ends_with(inner_path) {
                        matched_index = Some(i);
                        break;
                    }
                }
            }
            let target_idx = matched_index.ok_or_else(|| {
                anyhow::anyhow!("Entry '{}' not found in zip archive", inner_path)
            })?;
            let mut entry = zip.by_index(target_idx)?;
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)?;
            Ok(buf)
        }
        ArchiveFormat::Tar => {
            let file = File::open(archive_path)?;
            let mut tar = tar::Archive::new(file);
            for entry in tar.entries()? {
                let mut e = entry?;
                let path_str = e.path()?.to_string_lossy().to_string();
                if path_str == inner_path || path_str.ends_with(inner_path) {
                    let mut buf = Vec::new();
                    e.read_to_end(&mut buf)?;
                    return Ok(buf);
                }
            }
            Err(anyhow::anyhow!(
                "Entry '{}' not found in tar archive",
                inner_path
            ))
        }
        ArchiveFormat::TarGz => {
            let file = File::open(archive_path)?;
            let dec = flate2::read::GzDecoder::new(file);
            let mut tar = tar::Archive::new(dec);
            for entry in tar.entries()? {
                let mut e = entry?;
                let path_str = e.path()?.to_string_lossy().to_string();
                if path_str == inner_path || path_str.ends_with(inner_path) {
                    let mut buf = Vec::new();
                    e.read_to_end(&mut buf)?;
                    return Ok(buf);
                }
            }
            Err(anyhow::anyhow!(
                "Entry '{}' not found in tar.gz archive",
                inner_path
            ))
        }
        ArchiveFormat::TarZst => {
            let file = File::open(archive_path)?;
            let dec = zstd::stream::Decoder::new(file)?;
            let mut tar = tar::Archive::new(dec);
            for entry in tar.entries()? {
                let mut e = entry?;
                let path_str = e.path()?.to_string_lossy().to_string();
                if path_str == inner_path || path_str.ends_with(inner_path) {
                    let mut buf = Vec::new();
                    e.read_to_end(&mut buf)?;
                    return Ok(buf);
                }
            }
            Err(anyhow::anyhow!(
                "Entry '{}' not found in tar.zst archive",
                inner_path
            ))
        }
        ArchiveFormat::SevenZip | ArchiveFormat::Rar => {
            uru_core::UruEngine::read_entry_bytes(archive_path, inner_path, 64 * 1024 * 1024)
                .map_err(|e| anyhow::anyhow!("Failed to read entry from archive: {}", e))
        }
    }
}

/// Render the content based on whether it is an image, source code/text, or raw binary.
pub fn render_quicklook(file_name: &str, data: &[u8], max_lines: usize, max_cols: usize) {
    let lower = file_name.to_ascii_lowercase();

    // Check for images
    if lower.ends_with(".png") || data.starts_with(b"\x89PNG\r\n\x1a\n") {
        if let Some((w, h, rgb)) = decode_png(data) {
            println!(
                "\x1b[1;36m┌── [IMAGE] {} ({}x{} PNG, 24-bit RGB) ────────────────────────┐\x1b[0m",
                file_name, w, h
            );
            render_image_halfblock(w, h, &rgb, max_cols);
            println!("\x1b[1;36m└────────────────────────────────────────────────────────────────────────┘\x1b[0m");
            return;
        }
    } else if lower.ends_with(".bmp") || data.starts_with(b"BM") {
        if let Some((w, h, rgb)) = decode_bmp(data) {
            println!(
                "\x1b[1;36m┌── [IMAGE] {} ({}x{} BMP, 24-bit RGB) ────────────────────────┐\x1b[0m",
                file_name, w, h
            );
            render_image_halfblock(w, h, &rgb, max_cols);
            println!("\x1b[1;36m└────────────────────────────────────────────────────────────────────────┘\x1b[0m");
            return;
        }
    } else if lower.ends_with(".ppm") || data.starts_with(b"P6") {
        if let Some((w, h, rgb)) = decode_ppm(data) {
            println!(
                "\x1b[1;36m┌── [IMAGE] {} ({}x{} PPM, 24-bit RGB) ────────────────────────┐\x1b[0m",
                file_name, w, h
            );
            render_image_halfblock(w, h, &rgb, max_cols);
            println!("\x1b[1;36m└────────────────────────────────────────────────────────────────────────┘\x1b[0m");
            return;
        }
    }

    // Check if valid UTF-8 text / source code
    if let Ok(text) = std::str::from_utf8(data) {
        render_syntax_highlighted(file_name, text, max_lines);
    } else {
        // Fallback: Hex dump
        render_hex_dump(file_name, data, 16 * 16);
    }
}

/// Render 24-bit half-block ANSI truecolor graphics directly to terminal.
pub fn render_image_halfblock(width: usize, height: usize, rgb: &[u8], max_cols: usize) {
    if width == 0 || height == 0 || rgb.len() < width * height * 3 {
        return;
    }

    // Maintain aspect ratio: terminal chars are ~2:1 height-to-width.
    // 1 half-block character displays 2 vertical pixels, making it ~1:1 square.
    let scale = if width > max_cols {
        max_cols as f64 / width as f64
    } else {
        1.0
    };

    let target_w = ((width as f64 * scale) as usize).max(1);
    let target_h = ((height as f64 * scale) as usize).max(1);

    // Render pairs of vertical rows
    let mut y = 0;
    while y < target_h {
        let mut line = String::with_capacity(target_w * 25);
        for x in 0..target_w {
            let src_x = (x as f64 / scale) as usize;
            let src_y1 = (y as f64 / scale) as usize;
            let src_y2 = ((y + 1) as f64 / scale) as usize;

            let idx1 = (src_y1.min(height - 1) * width + src_x.min(width - 1)) * 3;
            let r1 = rgb[idx1];
            let g1 = rgb[idx1 + 1];
            let b1 = rgb[idx1 + 2];

            let (r2, g2, b2) = if y + 1 < target_h && src_y2 < height {
                let idx2 = (src_y2 * width + src_x.min(width - 1)) * 3;
                (rgb[idx2], rgb[idx2 + 1], rgb[idx2 + 2])
            } else {
                (0, 0, 0)
            };

            // Foreground = top pixel, Background = bottom pixel, Unicode upper half block ▀ (\u{2580})
            line.push_str(&format!(
                "\x1b[38;2;{};{};{}m\x1b[48;2;{};{};{}m▀",
                r1, g1, b1, r2, g2, b2
            ));
        }
        line.push_str("\x1b[0m");
        println!("{}", line);
        y += 2;
    }
}

/// Render syntax-highlighted code with line numbers and keyword colors.
pub fn render_syntax_highlighted(file_name: &str, text: &str, max_lines: usize) {
    let lines: Vec<&str> = text.lines().collect();
    let total_lines = lines.len();

    println!(
        "\x1b[1;36m┌── [CODE] {} ({} lines, {} bytes) ──────────────────────────┐\x1b[0m",
        file_name,
        total_lines,
        text.len()
    );

    let display_count = total_lines.min(max_lines);
    for (i, line) in lines.iter().take(display_count).enumerate() {
        let num = i + 1;
        let highlighted = highlight_line(line, file_name);
        println!("\x1b[2;37m{:4} │ \x1b[0m{}", num, highlighted);
    }

    if total_lines > max_lines {
        println!("\x1b[2;33m     │ ... [Showing lines 1-{} of {}. Pass --all to view entire file]\x1b[0m", max_lines, total_lines);
    }
    println!("\x1b[1;36m└────────────────────────────────────────────────────────────────────────┘\x1b[0m");
}

fn highlight_line(line: &str, file_name: &str) -> String {
    let lower = file_name.to_ascii_lowercase();

    // Check for comments
    let (code_part, comment_part) = if line.contains("//") {
        let parts: Vec<&str> = line.splitn(2, "//").collect();
        (parts[0], Some(format!("//{}", parts[1])))
    } else if (lower.ends_with(".py")
        || lower.ends_with(".sh")
        || lower.ends_with(".toml")
        || lower.ends_with(".yaml"))
        && line.contains('#')
    {
        let parts: Vec<&str> = line.splitn(2, '#').collect();
        (parts[0], Some(format!("#{}", parts[1])))
    } else {
        (line, None)
    };

    let mut result = String::new();
    let words = code_part.split_inclusive(|c: char| !c.is_alphanumeric() && c != '_');

    for word in words {
        let token = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '_');
        if is_keyword(token) {
            let replaced = word.replace(token, &format!("\x1b[1;35m{}\x1b[0m", token));
            result.push_str(&replaced);
        } else if is_type_or_constant(token) {
            let replaced = word.replace(token, &format!("\x1b[1;36m{}\x1b[0m", token));
            result.push_str(&replaced);
        } else if token.parse::<f64>().is_ok() {
            let replaced = word.replace(token, &format!("\x1b[33m{}\x1b[0m", token));
            result.push_str(&replaced);
        } else {
            result.push_str(word);
        }
    }

    // Highlight strings in green
    let mut final_res = String::new();
    let mut in_str = false;
    let mut str_char = ' ';

    for c in result.chars() {
        if (c == '"' || c == '\'') && !in_str {
            in_str = true;
            str_char = c;
            final_res.push_str("\x1b[32m");
            final_res.push(c);
        } else if c == str_char && in_str {
            final_res.push(c);
            final_res.push_str("\x1b[0m");
            in_str = false;
        } else {
            final_res.push(c);
        }
    }
    if in_str {
        final_res.push_str("\x1b[0m");
    }

    if let Some(comment) = comment_part {
        final_res.push_str(&format!("\x1b[2;37m\x1b[3m{}\x1b[0m", comment));
    }

    final_res
}

fn is_keyword(s: &str) -> bool {
    matches!(
        s,
        "fn" | "pub"
            | "struct"
            | "enum"
            | "impl"
            | "let"
            | "mut"
            | "if"
            | "else"
            | "match"
            | "for"
            | "while"
            | "loop"
            | "return"
            | "break"
            | "continue"
            | "use"
            | "mod"
            | "def"
            | "class"
            | "import"
            | "from"
            | "as"
            | "with"
            | "try"
            | "except"
            | "function"
            | "const"
            | "var"
            | "async"
            | "await"
            | "export"
            | "default"
            | "SELECT"
            | "FROM"
            | "WHERE"
            | "INSERT"
            | "UPDATE"
            | "DELETE"
            | "JOIN"
    )
}

fn is_type_or_constant(s: &str) -> bool {
    matches!(
        s,
        "String"
            | "Vec"
            | "Option"
            | "Result"
            | "Path"
            | "PathBuf"
            | "File"
            | "true"
            | "false"
            | "None"
            | "Some"
            | "Ok"
            | "Err"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "usize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "isize"
            | "f32"
            | "f64"
            | "bool"
            | "self"
            | "Self"
    )
}

/// Formatted hex dump for binary files.
pub fn render_hex_dump(file_name: &str, data: &[u8], max_bytes: usize) {
    let display_len = data.len().min(max_bytes);
    println!(
        "\x1b[1;36m┌── [HEX] {} (Showing {} of {} bytes) ──────────────────────┐\x1b[0m",
        file_name,
        display_len,
        data.len()
    );

    let mut offset = 0;
    while offset < display_len {
        let chunk_len = (display_len - offset).min(16);
        let chunk = &data[offset..offset + chunk_len];

        let mut hex_str = String::with_capacity(50);
        for (i, &b) in chunk.iter().enumerate() {
            if i == 8 {
                hex_str.push(' ');
            }
            hex_str.push_str(&format!("{:02x} ", b));
        }
        while hex_str.len() < 50 {
            hex_str.push(' ');
        }

        let mut ascii_str = String::with_capacity(16);
        for &b in chunk {
            if b >= 32 && b <= 126 {
                ascii_str.push(b as char);
            } else {
                ascii_str.push('.');
            }
        }

        println!(
            "\x1b[2;37m{:08x}\x1b[0m │ {}│ \x1b[36m{}\x1b[0m",
            offset, hex_str, ascii_str
        );
        offset += 16;
    }
    println!("\x1b[1;36m└────────────────────────────────────────────────────────────────────────┘\x1b[0m");
}

// ─────────────────────────────────────────────────────────────────────────────
// Built-in Decoders for BMP, PPM, and PNG (Zero external heavy image dependencies)
// ─────────────────────────────────────────────────────────────────────────────

/// Lightweight uncompressed BMP decoder (supports 24-bit and 32-bit BMPs).
pub fn decode_bmp(data: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    if data.len() < 54 || &data[0..2] != b"BM" {
        return None;
    }

    let offset = u32::from_le_bytes(data[10..14].try_into().ok()?) as usize;
    let width = i32::from_le_bytes(data[18..22].try_into().ok()?).abs() as usize;
    let height = i32::from_le_bytes(data[22..26].try_into().ok()?).abs() as usize;
    let bpp = u16::from_le_bytes(data[28..30].try_into().ok()?);

    if (bpp != 24 && bpp != 32) || width == 0 || height == 0 || offset >= data.len() {
        return None;
    }

    let mut rgb = vec![0u8; width * height * 3];
    let row_stride = (width * (bpp as usize / 8) + 3) & !3; // 4-byte aligned rows

    for y in 0..height {
        // BMP is stored bottom-to-top
        let bmp_row = height - 1 - y;
        let row_start = offset + bmp_row * row_stride;
        if row_start + width * (bpp as usize / 8) > data.len() {
            continue;
        }

        for x in 0..width {
            let px_start = row_start + x * (bpp as usize / 8);
            let b = data[px_start];
            let g = data[px_start + 1];
            let r = data[px_start + 2];

            let dest_idx = (y * width + x) * 3;
            rgb[dest_idx] = r;
            rgb[dest_idx + 1] = g;
            rgb[dest_idx + 2] = b;
        }
    }

    Some((width, height, rgb))
}

/// Lightweight PPM (P6 binary) decoder.
pub fn decode_ppm(data: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    if data.len() < 15 || &data[0..2] != b"P6" {
        return None;
    }

    let s = std::str::from_utf8(data).ok()?;
    let mut tokens = s.split_whitespace();
    if tokens.next()? != "P6" {
        return None;
    }
    let w: usize = tokens.next()?.parse().ok()?;
    let h: usize = tokens.next()?.parse().ok()?;
    let max_val: usize = tokens.next()?.parse().ok()?;
    if max_val != 255 {
        return None;
    }

    // Header ends after 4 tokens plus 1 whitespace byte
    let header_end = data
        .windows(2)
        .position(|w| w == b"\n\n" || w[0] == b'\n')
        .unwrap_or(15)
        + 1;
    let payload = &data[header_end..];
    if payload.len() < w * h * 3 {
        return None;
    }

    Some((w, h, payload[..w * h * 3].to_vec()))
}

/// Lightweight PNG decoder for 24-bit RGB and 32-bit RGBA truecolor images.
pub fn decode_png(data: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    if data.len() < 33 || &data[0..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }

    // Parse IHDR
    let width = u32::from_be_bytes(data[16..20].try_into().ok()?) as usize;
    let height = u32::from_be_bytes(data[20..24].try_into().ok()?) as usize;
    let bit_depth = data[24];
    let color_type = data[25]; // 2 = RGB, 6 = RGBA

    if bit_depth != 8 || (color_type != 2 && color_type != 6) {
        return None;
    }

    let bpp = if color_type == 6 { 4 } else { 3 };

    // Collect all IDAT chunks
    let mut idat_data = Vec::new();
    let mut pos = 8;
    while pos + 8 < data.len() {
        let chunk_len = u32::from_be_bytes(data[pos..pos + 4].try_into().ok()?) as usize;
        let chunk_type = &data[pos + 4..pos + 8];
        if chunk_type == b"IDAT" && pos + 8 + chunk_len <= data.len() {
            idat_data.extend_from_slice(&data[pos + 8..pos + 8 + chunk_len]);
        }
        pos += 12 + chunk_len;
    }

    if idat_data.is_empty() {
        return None;
    }

    // Decompress with Zlib
    let mut decoder = ZlibDecoder::new(&idat_data[..]);
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed).ok()?;

    let row_len = 1 + width * bpp;
    if decompressed.len() < height * row_len {
        return None;
    }

    let mut rgb = vec![0u8; width * height * 3];
    let mut prev_row = vec![0u8; width * bpp];
    let mut cur_row = vec![0u8; width * bpp];

    for y in 0..height {
        let row_start = y * row_len;
        let filter_type = decompressed[row_start];
        let raw = &decompressed[row_start + 1..row_start + row_len];

        // Unfilter scanline
        for i in 0..raw.len() {
            let a = if i >= bpp { cur_row[i - bpp] as i32 } else { 0 };
            let b = prev_row[i] as i32;
            let c = if i >= bpp {
                prev_row[i - bpp] as i32
            } else {
                0
            };

            let val = match filter_type {
                0 => raw[i] as i32,
                1 => (raw[i] as i32 + a) & 0xFF,
                2 => (raw[i] as i32 + b) & 0xFF,
                3 => (raw[i] as i32 + (a + b) / 2) & 0xFF,
                4 => {
                    let p = a + b - c;
                    let pa = (p - a).abs();
                    let pb = (p - b).abs();
                    let pc = (p - c).abs();
                    let pr = if pa <= pb && pa <= pc {
                        a
                    } else if pb <= pc {
                        b
                    } else {
                        c
                    };
                    (raw[i] as i32 + pr) & 0xFF
                }
                _ => raw[i] as i32,
            };
            cur_row[i] = val as u8;
        }

        // Copy into RGB buffer
        for x in 0..width {
            let src_i = x * bpp;
            let dest_i = (y * width + x) * 3;
            rgb[dest_i] = cur_row[src_i];
            rgb[dest_i + 1] = cur_row[src_i + 1];
            rgb[dest_i + 2] = cur_row[src_i + 2];
        }

        prev_row.copy_from_slice(&cur_row);
    }

    Some((width, height, rgb))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bmp_decoding() {
        // Construct a small 2x2 24-bit BMP image
        let mut bmp = vec![
            b'B', b'M', // Magic
            70, 0, 0, 0, // File size (54 header + 16 image data with padding)
            0, 0, 0, 0, // Reserved
            54, 0, 0, 0, // Offset to data
            40, 0, 0, 0, // DIB Header size (40)
            2, 0, 0, 0, // Width 2
            2, 0, 0, 0, // Height 2
            1, 0, // Color planes 1
            24, 0, // 24 BPP
            0, 0, 0, 0, // No compression
            16, 0, 0, 0, // Image size
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        // 2 rows of 2 pixels (BGR format with 2 bytes padding to 4 bytes per row)
        // Row 1 (bottom): Red (0, 0, 255), Green (0, 255, 0), padding (0, 0)
        bmp.extend_from_slice(&[0, 0, 255, 0, 255, 0, 0, 0]);
        // Row 2 (top): Blue (255, 0, 0), White (255, 255, 255), padding (0, 0)
        bmp.extend_from_slice(&[255, 0, 0, 255, 255, 255, 0, 0]);

        let (w, h, rgb) = decode_bmp(&bmp).unwrap();
        assert_eq!(w, 2);
        assert_eq!(h, 2);
        // Top-left should be Blue (255, 0, 0)
        assert_eq!(&rgb[0..3], &[0, 0, 255]); // Note BMP stores BGR so r=255, g=0, b=0
    }

    #[test]
    fn test_highlight_syntax_keywords() {
        let line = "pub fn main() -> Result<(), CoreError> {";
        let highlighted = highlight_line(line, "main.rs");
        assert!(highlighted.contains("\x1b[1;35mpub\x1b[0m"));
        assert!(highlighted.contains("\x1b[1;35mfn\x1b[0m"));
    }
}
