// Pure-Rust build script that:
// 1. Decodes `assets/logo.png` (RGBA PNG) with a zero-dependency RFC 1950/1951 DEFLATE decoder.
// 2. Strips isolated stray dust speckles outside the main padlock silhouette and computes exact opaque bounds.
// 3. Emits a spec-compliant Win64 COFF `.rsrc` object containing:
//    - `RT_MANIFEST` (ID 24: ComCtl32 v6, PerMonitorV2, longPathAware)
//    - Multi-resolution `RT_ICON` (IDs 1..8: 256, 64, 48, 40, 32, 24, 20, 16 px PNG-in-ICO)
//    - `RT_GROUP_ICON` (ID 1 referencing all 8 icon sizes)
// 4. Emits a high-res (`96px` tall, aspect-preserving) premultiplied BGRA header logo into `OUT_DIR/logo_header.bgra`
//    for razor-sharp native alpha-blended rendering in the GUI header.
//
// Zero external tools (`rc.exe` / `windres`) and zero external crate dependencies.
//
// NOTE: this file is also textually included by `installer/build.rs` (same pipeline, different
// manifest) — so it must not use `//!` inner doc comments, and `include_bytes!` paths here
// always resolve relative to THIS file's directory.

use std::collections::VecDeque;
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/logo.png");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let obj_path = out_dir.join("items_unlocker_rsrc.o");
    let header_logo_path = out_dir.join("logo_header.bgra");
    let version = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.5.7".to_string());
    // Shared pipeline: the standalone `installer/` crate re-runs this script and gets an
    // elevated `requireAdministrator` manifest under the `Items_Unlocker_Setup` identity.
    let (manifest_name, manifest_level, manifest_desc) = match env::var("CARGO_PKG_NAME").as_deref() {
        Ok("Items_Unlocker_Setup") => (
            "Items_Unlocker_Setup",
            "requireAdministrator",
            "Items_Unlocker Setup - Pure Rust Windows Installer",
        ),
        _ => (
            "Items_Unlocker",
            "highestAvailable",
            "Items_Unlocker - Pure Rust Windows File &amp; Folder Unlocker",
        ),
    };
    if manifest_name == "Items_Unlocker_Setup" {
        // The setup binary embeds the application executable at compile time.
        let app_exe = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
            .join("../target/release/Items_Unlocker.exe");
        assert!(
            app_exe.exists(),
            "Items_Unlocker.exe introuvable — compilez d'abord l'application avec `cargo build --release` à la racine du dépôt (attendu : {})",
            app_exe.display()
        );
    }

    let logo = decode_png_rgba(include_bytes!("assets/logo.png"));
    let cleaned = remove_isolated_speckles(&logo, 8, 512);
    let bounds = opaque_bounds(&cleaned, 8);

    // Square crop preserving exact aspect ratio for Windows `.ico` multi-size resources.
    // Full coverage: titlebar (16/20/32), Explorer details & tiles (16/20/24/32),
    // Alt-Tab & taskbar (32/48/64), desktop large views & high DPI (256).
    let sq_crop = centered_square_crop(bounds);
    let icon_sizes: [(u32, u16); 8] = [(256, 1), (64, 2), (48, 3), (40, 4), (32, 5), (24, 6), (20, 7), (16, 8)];
    let icons: Vec<(u32, u16, Vec<u8>)> = icon_sizes
        .iter()
        .map(|&(sz, id)| {
            let resized = resize_premul(&cleaned, sq_crop, sz, sz);
            let png = encode_uncompressed_png(sz, sz, &resized);
            (sz, id, png)
        })
        .collect();

    // High-res aspect-preserving header logo (height = 96px, width = ~65px) for crisp 100%-200% DPI display
    let header_h: u32 = 96;
    let bw = bounds.max_x - bounds.min_x + 1;
    let bh = bounds.max_y - bounds.min_y + 1;
    let header_w = (((header_h as f64) * (bw as f64) / (bh as f64)).round() as u32).max(1);
    let header_bgra = resize_premul_bgra(&cleaned, bounds, header_w, header_h);
    let mut header_blob = Vec::with_capacity(8 + header_bgra.len());
    header_blob.extend_from_slice(&header_w.to_le_bytes());
    header_blob.extend_from_slice(&header_h.to_le_bytes());
    header_blob.extend_from_slice(&header_bgra);
    fs::write(&header_logo_path, &header_blob).expect("failed to write header logo bgra");

    let (rsrc_bytes, reloc_offsets) = build_rsrc_section(&version, &icons, manifest_name, manifest_level, manifest_desc);
    let obj_bytes = wrap_in_win64_coff_obj(&rsrc_bytes, &reloc_offsets);
    fs::write(&obj_path, &obj_bytes).expect("failed to write COFF .rsrc object");
    println!("cargo:rustc-link-arg={}", obj_path.display());
}

// ============================================================================
// Pure-Rust Zero-Dependency PNG Decoder (IHDR + IDAT + RFC 1950/1951 DEFLATE)
// ============================================================================

struct RgbaImage {
    w: u32,
    h: u32,
    data: Vec<u8>, // Straight RGBA, row-major
}

fn decode_png_rgba(bytes: &[u8]) -> RgbaImage {
    assert!(bytes.len() >= 33 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n", "invalid PNG signature");

    let mut pos = 8usize;
    let mut width = 0u32;
    let mut height = 0u32;
    let mut bit_depth = 0u8;
    let mut color_type = 0u8;
    let mut idat = Vec::new();

    while pos + 12 <= bytes.len() {
        let len = u32::from_be_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
        let tag = &bytes[pos + 4..pos + 8];
        let data_start = pos + 8;
        let data_end = data_start + len;
        assert!(data_end + 4 <= bytes.len(), "truncated PNG chunk");
        let payload = &bytes[data_start..data_end];

        if tag == b"IHDR" && payload.len() == 13 {
            width = u32::from_be_bytes(payload[0..4].try_into().unwrap());
            height = u32::from_be_bytes(payload[4..8].try_into().unwrap());
            bit_depth = payload[8];
            color_type = payload[9];
            assert_eq!(payload[10], 0, "unsupported PNG compression");
            assert_eq!(payload[11], 0, "unsupported PNG filter method");
            assert_eq!(payload[12], 0, "unsupported PNG interlace");
        } else if tag == b"IDAT" {
            idat.extend_from_slice(payload);
        } else if tag == b"IEND" {
            break;
        }
        pos = data_end + 4;
    }

    assert!(width > 0 && height > 0 && bit_depth == 8, "expected 8-bit PNG");
    let bpp: usize = match color_type {
        2 => 3, // RGB
        6 => 4, // RGBA
        other => panic!("unsupported PNG color type {other}"),
    };

    let raw = inflate_zlib(&idat);
    let row_bytes = (width as usize) * bpp;
    assert!(raw.len() >= (row_bytes + 1) * (height as usize), "inflated PNG too short");

    let mut recon = vec![0u8; row_bytes * (height as usize)];
    for y in 0..(height as usize) {
        let filter = raw[y * (row_bytes + 1)];
        let src = &raw[y * (row_bytes + 1) + 1..y * (row_bytes + 1) + 1 + row_bytes];
        let row_off = y * row_bytes;
        for x in 0..row_bytes {
            let a = if x >= bpp { recon[row_off + x - bpp] } else { 0 };
            let b = if y > 0 { recon[row_off - row_bytes + x] } else { 0 };
            let c = if y > 0 && x >= bpp {
                recon[row_off - row_bytes + x - bpp]
            } else {
                0
            };
            recon[row_off + x] = match filter {
                0 => src[x],
                1 => src[x].wrapping_add(a),
                2 => src[x].wrapping_add(b),
                3 => src[x].wrapping_add(((a as u16 + b as u16) / 2) as u8),
                4 => src[x].wrapping_add(paeth(a, b, c)),
                other => panic!("unknown PNG filter {other}"),
            };
        }
    }

    let mut rgba = vec![0u8; (width as usize) * (height as usize) * 4];
    for i in 0..(width as usize * height as usize) {
        rgba[i * 4] = recon[i * bpp];
        rgba[i * 4 + 1] = recon[i * bpp + 1];
        rgba[i * 4 + 2] = recon[i * bpp + 2];
        rgba[i * 4 + 3] = if bpp == 4 { recon[i * 4 + 3] } else { 255 };
    }

    RgbaImage { w: width, h: height, data: rgba }
}

#[inline]
fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let ai = a as i32;
    let bi = b as i32;
    let ci = c as i32;
    let p = ai + bi - ci;
    let pa = (p - ai).abs();
    let pb = (p - bi).abs();
    let pc = (p - ci).abs();
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

fn inflate_zlib(zlib: &[u8]) -> Vec<u8> {
    assert!(zlib.len() >= 6, "zlib stream too short");
    let cmf = zlib[0];
    let flg = zlib[1];
    assert_eq!((cmf & 0x0F), 8, "expected DEFLATE compression method");
    assert_eq!(((cmf as u16) * 256 + (flg as u16)) % 31, 0, "bad zlib header checksum");

    let mut br = BitReader::new(&zlib[2..]);
    let mut out = Vec::new();
    loop {
        let bfinal = br.read_bits(1);
        let btype = br.read_bits(2);
        match btype {
            0 => {
                // Stored block
                br.align_byte();
                let len = br.read_u16_le() as usize;
                let nlen = br.read_u16_le();
                assert_eq!(len as u16, !nlen, "corrupt stored deflate block");
                out.extend_from_slice(br.read_slice(len));
            }
            1 => {
                // Fixed Huffman block
                decode_huffman_block(&mut br, &fixed_lit_tree(), &fixed_dist_tree(), &mut out);
            }
            2 => {
                // Dynamic Huffman block
                let hlit = br.read_bits(5) as usize + 257;
                let hdist = br.read_bits(5) as usize + 1;
                let hclen = br.read_bits(4) as usize + 4;
                const CL_ORDER: [usize; 19] = [
                    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
                ];
                let mut cl_lens = [0u8; 19];
                for &sym in CL_ORDER.iter().take(hclen) {
                    cl_lens[sym] = br.read_bits(3) as u8;
                }
                let cl_tree = HuffTree::from_lengths(&cl_lens);
                let total = hlit + hdist;
                let mut lens = Vec::with_capacity(total);
                while lens.len() < total {
                    let sym = cl_tree.decode(&mut br);
                    match sym {
                        0..=15 => lens.push(sym as u8),
                        16 => {
                            let rep = br.read_bits(2) as usize + 3;
                            let prev = *lens.last().expect("repeat without previous length");
                            lens.resize(lens.len() + rep, prev);
                        }
                        17 => {
                            let rep = br.read_bits(3) as usize + 3;
                            lens.resize(lens.len() + rep, 0);
                        }
                        18 => {
                            let rep = br.read_bits(7) as usize + 11;
                            lens.resize(lens.len() + rep, 0);
                        }
                        _ => panic!("invalid code-length symbol"),
                    }
                }
                let lit_tree = HuffTree::from_lengths(&lens[..hlit]);
                let dist_tree = HuffTree::from_lengths(&lens[hlit..hlit + hdist]);
                decode_huffman_block(&mut br, &lit_tree, &dist_tree, &mut out);
            }
            _ => panic!("invalid DEFLATE block type"),
        }
        if bfinal != 0 {
            break;
        }
    }
    out
}

struct BitReader<'a> {
    data: &'a [u8],
    byte_pos: usize,
    bit_buf: u64,
    bit_cnt: u32,
}

impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, byte_pos: 0, bit_buf: 0, bit_cnt: 0 }
    }

    #[inline]
    fn ensure(&mut self, n: u32) {
        while self.bit_cnt < n && self.byte_pos < self.data.len() {
            self.bit_buf |= (self.data[self.byte_pos] as u64) << self.bit_cnt;
            self.byte_pos += 1;
            self.bit_cnt += 8;
        }
    }

    #[inline]
    fn read_bits(&mut self, n: u32) -> u32 {
        if n == 0 {
            return 0;
        }
        self.ensure(n);
        let val = (self.bit_buf & ((1u64 << n) - 1)) as u32;
        self.bit_buf >>= n;
        self.bit_cnt -= n;
        val
    }

    fn align_byte(&mut self) {
        let drop = self.bit_cnt % 8;
        self.read_bits(drop);
    }

    fn read_u16_le(&mut self) -> u16 {
        let lo = self.read_bits(8) as u16;
        let hi = self.read_bits(8) as u16;
        lo | (hi << 8)
    }

    fn read_slice(&mut self, len: usize) -> &'a [u8] {
        // Rewind unread full bytes sitting in bit_buf
        let buffered_bytes = (self.bit_cnt / 8) as usize;
        self.byte_pos -= buffered_bytes;
        self.bit_buf = 0;
        self.bit_cnt = 0;
        let slice = &self.data[self.byte_pos..self.byte_pos + len];
        self.byte_pos += len;
        slice
    }
}

struct HuffTree {
    counts: [u16; 16],
    symbols: Vec<u16>,
}

impl HuffTree {
    fn from_lengths(lens: &[u8]) -> Self {
        let mut counts = [0u16; 16];
        for &l in lens {
            if l > 0 {
                counts[l as usize] += 1;
            }
        }
        let mut offsets = [0usize; 16];
        let mut sum = 0usize;
        for bits in 1..16 {
            offsets[bits] = sum;
            sum += counts[bits] as usize;
        }
        let mut symbols = vec![0u16; sum];
        for (sym, &l) in lens.iter().enumerate() {
            if l > 0 {
                let idx = offsets[l as usize];
                symbols[idx] = sym as u16;
                offsets[l as usize] += 1;
            }
        }
        Self { counts, symbols }
    }

    fn decode(&self, br: &mut BitReader) -> u16 {
        let mut code = 0i32;
        let mut first = 0i32;
        let mut index = 0usize;
        for len in 1..16 {
            code |= br.read_bits(1) as i32;
            let count = self.counts[len] as i32;
            if code - count < first {
                return self.symbols[index + (code - first) as usize];
            }
            index += count as usize;
            first = (first + count) << 1;
            code <<= 1;
        }
        panic!("invalid Huffman code")
    }
}

fn fixed_lit_tree() -> HuffTree {
    let mut lens = [0u8; 288];
    lens[0..144].fill(8);
    lens[144..256].fill(9);
    lens[256..280].fill(7);
    lens[280..288].fill(8);
    HuffTree::from_lengths(&lens)
}

fn fixed_dist_tree() -> HuffTree {
    HuffTree::from_lengths(&[5u8; 32])
}

fn decode_huffman_block(br: &mut BitReader, lit: &HuffTree, dist: &HuffTree, out: &mut Vec<u8>) {
    const LEN_BASE: [usize; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LEN_EXTRA: [u32; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASE: [usize; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u32; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];
    loop {
        let sym = lit.decode(br) as usize;
        if sym < 256 {
            out.push(sym as u8);
        } else if sym == 256 {
            break;
        } else {
            let li = sym - 257;
            let length = LEN_BASE[li] + br.read_bits(LEN_EXTRA[li]) as usize;
            let di = dist.decode(br) as usize;
            let distance = DIST_BASE[di] + br.read_bits(DIST_EXTRA[di]) as usize;
            for _ in 0..length {
                let b = out[out.len() - distance];
                out.push(b);
            }
        }
    }
}

// ============================================================================
// Image Cleanup, Cropping & Premultiplied-Alpha Area Downsampling
// ============================================================================

#[derive(Clone, Copy)]
struct Bounds {
    min_x: u32,
    min_y: u32,
    max_x: u32,
    max_y: u32,
}

fn remove_isolated_speckles(img: &RgbaImage, alpha_thresh: u8, min_area: usize) -> RgbaImage {
    let w = img.w as usize;
    let h = img.h as usize;
    let mut data = img.data.clone();
    let mut visited = vec![false; w * h];
    let mut queue = VecDeque::new();

    for y in 0..h {
        for x in 0..w {
            let start = y * w + x;
            if visited[start] || data[start * 4 + 3] <= alpha_thresh {
                continue;
            }
            visited[start] = true;
            queue.clear();
            queue.push_back(start);
            let mut comp = Vec::new();
            while let Some(idx) = queue.pop_front() {
                comp.push(idx);
                let cx = idx % w;
                let cy = idx / w;
                let neighbors = [
                    cx.checked_sub(1).map(|nx| cy * w + nx),
                    (cx + 1 < w).then(|| cy * w + cx + 1),
                    cy.checked_sub(1).map(|ny| ny * w + cx),
                    (cy + 1 < h).then(|| (cy + 1) * w + cx),
                ];
                for n in neighbors.into_iter().flatten() {
                    if !visited[n] && data[n * 4 + 3] > alpha_thresh {
                        visited[n] = true;
                        queue.push_back(n);
                    }
                }
            }
            if comp.len() < min_area {
                for idx in comp {
                    data[idx * 4..idx * 4 + 4].fill(0);
                }
            }
        }
    }

    RgbaImage { w: img.w, h: img.h, data }
}

fn opaque_bounds(img: &RgbaImage, alpha_thresh: u8) -> Bounds {
    let mut min_x = img.w;
    let mut min_y = img.h;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    for y in 0..img.h {
        for x in 0..img.w {
            let idx = ((y * img.w + x) * 4) as usize;
            if img.data[idx + 3] > alpha_thresh {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if max_x < min_x {
        Bounds { min_x: 0, min_y: 0, max_x: img.w - 1, max_y: img.h - 1 }
    } else {
        Bounds { min_x, min_y, max_x, max_y }
    }
}

fn centered_square_crop(b: Bounds) -> Bounds {
    let cw = b.max_x - b.min_x + 1;
    let ch = b.max_y - b.min_y + 1;
    let side = (((cw.max(ch) as f64) * 1.12).round() as u32).max(cw.max(ch));
    let cx = (b.min_x + b.max_x) / 2;
    let cy = (b.min_y + b.max_y) / 2;
    let half = side / 2;
    Bounds {
        min_x: cx.saturating_sub(half),
        min_y: cy.saturating_sub(half),
        max_x: cx.saturating_sub(half) + side - 1,
        max_y: cy.saturating_sub(half) + side - 1,
    }
}

/// High-quality premultiplied-alpha box-area downsampler returning straight RGBA bytes.
fn resize_premul(img: &RgbaImage, crop: Bounds, dst_w: u32, dst_h: u32) -> Vec<u8> {
    let src_w = (crop.max_x - crop.min_x + 1) as f64;
    let src_h = (crop.max_y - crop.min_y + 1) as f64;
    let sx = src_w / (dst_w as f64);
    let sy = src_h / (dst_h as f64);
    let mut out = vec![0u8; (dst_w * dst_h * 4) as usize];

    for dy in 0..dst_h {
        let y0 = crop.min_y as f64 + (dy as f64) * sy;
        let y1 = y0 + sy;
        let iy0 = (y0.floor() as i32).clamp(0, img.h as i32 - 1) as u32;
        let iy1 = ((y1.ceil() as i32) - 1).clamp(iy0 as i32, img.h as i32 - 1) as u32;

        for dx in 0..dst_w {
            let x0 = crop.min_x as f64 + (dx as f64) * sx;
            let x1 = x0 + sx;
            let ix0 = (x0.floor() as i32).clamp(0, img.w as i32 - 1) as u32;
            let ix1 = ((x1.ceil() as i32) - 1).clamp(ix0 as i32, img.w as i32 - 1) as u32;

            let mut sum_a = 0.0f64;
            let mut sum_r = 0.0f64;
            let mut sum_g = 0.0f64;
            let mut sum_b = 0.0f64;
            let mut sum_w = 0.0f64;

            for py in iy0..=iy1 {
                let wy = ((py as f64 + 1.0).min(y1) - (py as f64).max(y0)).max(0.0);
                for px in ix0..=ix1 {
                    let wx = ((px as f64 + 1.0).min(x1) - (px as f64).max(x0)).max(0.0);
                    let weight = wx * wy;
                    if weight <= 0.0 {
                        continue;
                    }
                    let idx = ((py * img.w + px) * 4) as usize;
                    let a = img.data[idx + 3] as f64 / 255.0;
                    sum_r += img.data[idx] as f64 * a * weight;
                    sum_g += img.data[idx + 1] as f64 * a * weight;
                    sum_b += img.data[idx + 2] as f64 * a * weight;
                    sum_a += a * weight;
                    sum_w += weight;
                }
            }

            let dst_idx = ((dy * dst_w + dx) * 4) as usize;
            if sum_w > 0.0 && sum_a > 1e-6 {
                let a_norm = (sum_a / sum_w).clamp(0.0, 1.0);
                let r = (sum_r / sum_a).round().clamp(0.0, 255.0) as u8;
                let g = (sum_g / sum_a).round().clamp(0.0, 255.0) as u8;
                let b = (sum_b / sum_a).round().clamp(0.0, 255.0) as u8;
                let a = (a_norm * 255.0).round().clamp(0.0, 255.0) as u8;
                out[dst_idx..dst_idx + 4].copy_from_slice(&[r, g, b, a]);
            }
        }
    }
    out
}

/// Downsamples to top-down **premultiplied BGRA** (`B, G, R, A` where RGB are already multiplied by A)
/// ready for direct alpha-blending in GDI.
fn resize_premul_bgra(img: &RgbaImage, crop: Bounds, dst_w: u32, dst_h: u32) -> Vec<u8> {
    let src_w = (crop.max_x - crop.min_x + 1) as f64;
    let src_h = (crop.max_y - crop.min_y + 1) as f64;
    let sx = src_w / (dst_w as f64);
    let sy = src_h / (dst_h as f64);
    let mut out = vec![0u8; (dst_w * dst_h * 4) as usize];

    for dy in 0..dst_h {
        let y0 = crop.min_y as f64 + (dy as f64) * sy;
        let y1 = y0 + sy;
        let iy0 = (y0.floor() as i32).clamp(0, img.h as i32 - 1) as u32;
        let iy1 = ((y1.ceil() as i32) - 1).clamp(iy0 as i32, img.h as i32 - 1) as u32;

        for dx in 0..dst_w {
            let x0 = crop.min_x as f64 + (dx as f64) * sx;
            let x1 = x0 + sx;
            let ix0 = (x0.floor() as i32).clamp(0, img.w as i32 - 1) as u32;
            let ix1 = ((x1.ceil() as i32) - 1).clamp(ix0 as i32, img.w as i32 - 1) as u32;

            let mut sum_a = 0.0f64;
            let mut sum_r = 0.0f64;
            let mut sum_g = 0.0f64;
            let mut sum_b = 0.0f64;
            let mut sum_w = 0.0f64;

            for py in iy0..=iy1 {
                let wy = ((py as f64 + 1.0).min(y1) - (py as f64).max(y0)).max(0.0);
                for px in ix0..=ix1 {
                    let wx = ((px as f64 + 1.0).min(x1) - (px as f64).max(x0)).max(0.0);
                    let weight = wx * wy;
                    if weight <= 0.0 {
                        continue;
                    }
                    let idx = ((py * img.w + px) * 4) as usize;
                    let a = img.data[idx + 3] as f64 / 255.0;
                    sum_r += img.data[idx] as f64 * a * weight;
                    sum_g += img.data[idx + 1] as f64 * a * weight;
                    sum_b += img.data[idx + 2] as f64 * a * weight;
                    sum_a += a * weight;
                    sum_w += weight;
                }
            }

            let dst_idx = ((dy * dst_w + dx) * 4) as usize;
            if sum_w > 0.0 {
                let a = (sum_a / sum_w).clamp(0.0, 1.0);
                out[dst_idx] = (sum_b / sum_w).round().clamp(0.0, 255.0) as u8;
                out[dst_idx + 1] = (sum_g / sum_w).round().clamp(0.0, 255.0) as u8;
                out[dst_idx + 2] = (sum_r / sum_w).round().clamp(0.0, 255.0) as u8;
                out[dst_idx + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

// ============================================================================
// Pure-Rust Uncompressed PNG Encoder (PNG-in-ICO, native since Windows Vista)
// ============================================================================

fn encode_uncompressed_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let mut png = Vec::with_capacity(rgba.len() + 128);
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // RGBA
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    push_png_chunk(&mut png, b"IHDR", &ihdr);

    let row_bytes = (width as usize) * 4;
    let mut raw = Vec::with_capacity((row_bytes + 1) * (height as usize));
    for y in 0..height as usize {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * row_bytes..(y + 1) * row_bytes]);
    }

    let adler = adler32(&raw);
    let mut zlib = Vec::with_capacity(raw.len() + 32);
    zlib.push(0x78);
    zlib.push(0x01);
    let mut offset = 0usize;
    while offset < raw.len() {
        let chunk_len = (raw.len() - offset).min(65535);
        let is_final = offset + chunk_len == raw.len();
        zlib.push(if is_final { 1 } else { 0 });
        let len_u16 = chunk_len as u16;
        zlib.extend_from_slice(&len_u16.to_le_bytes());
        zlib.extend_from_slice(&(!len_u16).to_le_bytes());
        zlib.extend_from_slice(&raw[offset..offset + chunk_len]);
        offset += chunk_len;
    }
    zlib.extend_from_slice(&adler.to_be_bytes());
    push_png_chunk(&mut png, b"IDAT", &zlib);
    push_png_chunk(&mut png, b"IEND", &[]);
    png
}

fn push_png_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let crc = crc32(tag, data);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32(tag: &[u8; 4], data: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in tag.iter().chain(data.iter()) {
        c ^= b as u32;
        for _ in 0..8 {
            let mask = (c & 1).wrapping_neg();
            c = (c >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !c
}

fn adler32(data: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65521;
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + byte as u32) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

// ============================================================================
// Spec-Compliant Win64 COFF `.rsrc` Builder (Multi-Icon + RT_MANIFEST)
// ============================================================================

fn wrap_in_win64_coff_obj(rsrc: &[u8], reloc_offsets: &[u32]) -> Vec<u8> {
    const COFF_FILE_HEADER_SIZE: u32 = 20;
    const COFF_SECTION_HEADER_SIZE: u32 = 40;
    const COFF_RELOC_SIZE: u32 = 10;
    const COFF_SYMBOL_SIZE: u32 = 18;
    const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;
    const IMAGE_SCN_CNT_INITIALIZED_DATA: u32 = 0x0000_0040;
    const IMAGE_SCN_MEM_READ: u32 = 0x4000_0000;
    const IMAGE_REL_AMD64_ADDR32NB: u16 = 0x0003;
    const IMAGE_SYM_CLASS_STATIC: u8 = 3;

    let raw_data_offset = COFF_FILE_HEADER_SIZE + COFF_SECTION_HEADER_SIZE;
    let reloc_table_offset = raw_data_offset + rsrc.len() as u32;
    let sym_table_offset = reloc_table_offset + (reloc_offsets.len() as u32) * COFF_RELOC_SIZE;
    let str_table_offset = sym_table_offset + COFF_SYMBOL_SIZE;

    let total_size = str_table_offset as usize + 4;
    let mut obj = Vec::with_capacity(total_size);

    // 1. COFF File Header (20 bytes)
    obj.extend_from_slice(&IMAGE_FILE_MACHINE_AMD64.to_le_bytes());
    obj.extend_from_slice(&1u16.to_le_bytes());
    obj.extend_from_slice(&0u32.to_le_bytes());
    obj.extend_from_slice(&sym_table_offset.to_le_bytes());
    obj.extend_from_slice(&1u32.to_le_bytes());
    obj.extend_from_slice(&0u16.to_le_bytes()); // SizeOfOptionalHeader = 0
    obj.extend_from_slice(&0u16.to_le_bytes());

    // 2. Section Header #1: ".rsrc" (40 bytes)
    obj.extend_from_slice(b".rsrc\0\0\0");
    obj.extend_from_slice(&0u32.to_le_bytes());
    obj.extend_from_slice(&0u32.to_le_bytes());
    obj.extend_from_slice(&(rsrc.len() as u32).to_le_bytes());
    obj.extend_from_slice(&raw_data_offset.to_le_bytes());
    obj.extend_from_slice(&reloc_table_offset.to_le_bytes());
    obj.extend_from_slice(&0u32.to_le_bytes());
    obj.extend_from_slice(&(reloc_offsets.len() as u16).to_le_bytes());
    obj.extend_from_slice(&0u16.to_le_bytes());
    obj.extend_from_slice(&(IMAGE_SCN_CNT_INITIALIZED_DATA | IMAGE_SCN_MEM_READ).to_le_bytes());
    debug_assert_eq!(obj.len() as u32, raw_data_offset);

    // 3. Raw `.rsrc` payload
    obj.extend_from_slice(rsrc);
    debug_assert_eq!(obj.len() as u32, reloc_table_offset);

    // 4. Base Relocations (`IMAGE_REL_AMD64_ADDR32NB` -> `.rsrc`)
    for &off in reloc_offsets {
        obj.extend_from_slice(&off.to_le_bytes());
        obj.extend_from_slice(&0u32.to_le_bytes());
        obj.extend_from_slice(&IMAGE_REL_AMD64_ADDR32NB.to_le_bytes());
    }
    debug_assert_eq!(obj.len() as u32, sym_table_offset);

    // 5. COFF Symbol Table (1 static `.rsrc` symbol)
    obj.extend_from_slice(b".rsrc\0\0\0");
    obj.extend_from_slice(&0u32.to_le_bytes());
    obj.extend_from_slice(&1i16.to_le_bytes());
    obj.extend_from_slice(&0u16.to_le_bytes());
    obj.push(IMAGE_SYM_CLASS_STATIC);
    obj.push(0);
    debug_assert_eq!(obj.len() as u32, str_table_offset);

    // 6. Empty COFF String Table
    obj.extend_from_slice(&4u32.to_le_bytes());
    debug_assert_eq!(obj.len(), total_size);

    obj
}

fn align4(buf: &mut Vec<u8>) {
    while !buf.len().is_multiple_of(4) {
        buf.push(0);
    }
}

/// Builds `.rsrc` with 3 root types:
/// - `RT_ICON` (3): IDs 1..N
/// - `RT_GROUP_ICON` (14): ID 1 referencing all icons
/// - `RT_MANIFEST` (24): ID 1
fn build_rsrc_section(
    version: &str,
    icons: &[(u32, u16, Vec<u8>)],
    manifest_name: &str,
    manifest_level: &str,
    manifest_desc: &str,
) -> (Vec<u8>, Vec<u32>) {
    let manifest = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="{version}.0" processorArchitecture="amd64" name="{manifest_name}" type="win32"/>
  <description>{manifest_desc}</description>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="{manifest_level}" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware>
    </windowsSettings>
  </application>
</assembly>"#
    );
    let manifest_utf8 = manifest.into_bytes();

    // Build GRPICONDIR (6-byte header + 14-byte entry per icon)
    let mut grp_icon = Vec::with_capacity(6 + icons.len() * 14);
    grp_icon.extend_from_slice(&0u16.to_le_bytes()); // Reserved
    grp_icon.extend_from_slice(&1u16.to_le_bytes()); // Type = 1 (Icon)
    grp_icon.extend_from_slice(&(icons.len() as u16).to_le_bytes());
    for (sz, id, png) in icons {
        grp_icon.push(if *sz >= 256 { 0 } else { *sz as u8 }); // Width
        grp_icon.push(if *sz >= 256 { 0 } else { *sz as u8 }); // Height
        grp_icon.push(0); // ColorCount
        grp_icon.push(0); // Reserved
        grp_icon.extend_from_slice(&1u16.to_le_bytes()); // Planes
        grp_icon.extend_from_slice(&32u16.to_le_bytes()); // BitCount
        grp_icon.extend_from_slice(&(png.len() as u32).to_le_bytes()); // BytesInRes
        grp_icon.extend_from_slice(&id.to_le_bytes()); // Icon resource ID
    }

    let n_icons = icons.len();
    let total_leaves = n_icons + 2; // N icons + 1 group icon + 1 manifest
    let dir_size = |entries: usize| -> u32 { 16 + (entries as u32) * 8 };

    let root_entries = 3u32;
    let l2_icon_entries = n_icons as u32;
    let l2_grp_entries = 1u32;
    let l2_man_entries = 1u32;

    let l2_icon_off = dir_size(root_entries as usize);
    let l2_grp_off = l2_icon_off + dir_size(l2_icon_entries as usize);
    let l2_man_off = l2_grp_off + dir_size(l2_grp_entries as usize);

    let mut cur = l2_man_off + dir_size(l2_man_entries as usize);
    let mut l3_icon_offs = Vec::with_capacity(n_icons);
    for _ in 0..n_icons {
        l3_icon_offs.push(cur);
        cur += dir_size(1);
    }
    let l3_grp_off = cur;
    cur += dir_size(1);
    let l3_man_off = cur;
    cur += dir_size(1);

    let data_entries_off = cur;
    let mut payload_cursor = data_entries_off + (total_leaves as u32) * 16;

    let mut icon_rvas = Vec::with_capacity(n_icons);
    for (_, _, png) in icons {
        icon_rvas.push(payload_cursor);
        payload_cursor += png.len() as u32;
    }
    let grp_rva = payload_cursor;
    payload_cursor += grp_icon.len() as u32;
    let man_rva = payload_cursor;
    payload_cursor += manifest_utf8.len() as u32;

    let mut buf = Vec::with_capacity(payload_cursor as usize + 4);

    let write_dir = |b: &mut Vec<u8>, num_id_entries: u16| {
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&0u16.to_le_bytes());
        b.extend_from_slice(&num_id_entries.to_le_bytes());
    };
    const IMAGE_RESOURCE_DATA_IS_DIRECTORY: u32 = 0x8000_0000;
    let write_dir_entry = |b: &mut Vec<u8>, id: u32, subdir_offset: u32| {
        b.extend_from_slice(&id.to_le_bytes());
        b.extend_from_slice(&(subdir_offset | IMAGE_RESOURCE_DATA_IS_DIRECTORY).to_le_bytes());
    };
    let write_leaf_entry = |b: &mut Vec<u8>, id: u32, data_entry_offset: u32| {
        b.extend_from_slice(&id.to_le_bytes());
        b.extend_from_slice(&data_entry_offset.to_le_bytes());
    };

    // Root Directory (3 = RT_ICON, 14 = RT_GROUP_ICON, 24 = RT_MANIFEST)
    write_dir(&mut buf, root_entries as u16);
    write_dir_entry(&mut buf, 3, l2_icon_off);
    write_dir_entry(&mut buf, 14, l2_grp_off);
    write_dir_entry(&mut buf, 24, l2_man_off);

    // Level 2: RT_ICON IDs
    write_dir(&mut buf, n_icons as u16);
    for (i, &(_, id, _)) in icons.iter().enumerate() {
        write_dir_entry(&mut buf, id as u32, l3_icon_offs[i]);
    }

    // Level 2: RT_GROUP_ICON ID 1
    write_dir(&mut buf, 1);
    write_dir_entry(&mut buf, 1, l3_grp_off);

    // Level 2: RT_MANIFEST ID 1
    write_dir(&mut buf, 1);
    write_dir_entry(&mut buf, 1, l3_man_off);

    // Level 3: Language 1033 (en-US) leaves + reloc list
    let mut relocs = Vec::with_capacity(total_leaves);
    let mut data_descs: Vec<(u32, u32)> = Vec::with_capacity(total_leaves);

    for (i, (_, _, png)) in icons.iter().enumerate() {
        write_dir(&mut buf, 1);
        write_leaf_entry(&mut buf, 1033, data_entries_off + (i as u32) * 16);
        relocs.push(data_entries_off + (i as u32) * 16);
        data_descs.push((icon_rvas[i], png.len() as u32));
    }
    write_dir(&mut buf, 1);
    write_leaf_entry(&mut buf, 1033, data_entries_off + (n_icons as u32) * 16);
    relocs.push(data_entries_off + (n_icons as u32) * 16);
    data_descs.push((grp_rva, grp_icon.len() as u32));

    write_dir(&mut buf, 1);
    write_leaf_entry(&mut buf, 1033, data_entries_off + ((n_icons + 1) as u32) * 16);
    relocs.push(data_entries_off + ((n_icons + 1) as u32) * 16);
    data_descs.push((man_rva, manifest_utf8.len() as u32));

    // Data Entry descriptors
    for (rva, size) in data_descs {
        buf.extend_from_slice(&rva.to_le_bytes());
        buf.extend_from_slice(&size.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&0u32.to_le_bytes());
    }
    debug_assert_eq!(buf.len() as u32, data_entries_off + (total_leaves as u32) * 16);

    // Payloads
    for (_, _, png) in icons {
        buf.extend_from_slice(png);
    }
    buf.extend_from_slice(&grp_icon);
    buf.extend_from_slice(&manifest_utf8);
    align4(&mut buf);

    (buf, relocs)
}
